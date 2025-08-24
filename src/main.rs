use aws_config::SdkConfig;
use aws_sdk_s3::{self as s3, Error, operation::put_object::PutObjectOutput};
use clap::Parser;
use dotenv::dotenv;
use walkdir::WalkDir;

// struct for all config (including API Keys, etc)
#[derive(Parser, Debug)]
struct R2FSConfig {
    // Configuration
    #[arg(long, env)]
    account_id: String,
    #[arg(long, env)]
    access_key_id: String,
    #[arg(long, env)]
    access_key_secret: String,

    // r2 specifics
    #[arg(long)]
    bucket_name: String,
    #[arg(long)]
    target_path: std::path::PathBuf,
}

async fn get_r2_config(config: &R2FSConfig) -> SdkConfig {
    let account_id = config.account_id.clone();
    let access_key_id = config.access_key_id.clone();
    let access_key_secret = config.access_key_secret.clone();

    // Configure the client
    let config = aws_config::from_env()
        .endpoint_url(format!("https://{}.r2.cloudflarestorage.com", account_id))
        .credentials_provider(aws_sdk_s3::config::Credentials::new(
            access_key_id,
            access_key_secret,
            None, // session token is not used with R2
            None,
            "R2",
        ))
        .region("auto")
        .load()
        .await;
    config
}

#[tokio::main]
async fn main() -> Result<(), s3::Error> {
    // Load all configuration
    dotenv().ok();
    let args = R2FSConfig::parse();

    let r2config = get_r2_config(&args).await;
    let client = s3::Client::new(&r2config);

    let bucket_name = args.bucket_name;
    let target_directory = args.target_path;

    let target_iterator = WalkDir::new(target_directory.clone());

    let mut upload_tasks: tokio::task::JoinSet<PutObjectOutput> = tokio::task::JoinSet::new();

    println!("Printing out all files that we need to upload -> ");
    for entry_init in target_iterator {
        let entry = entry_init.unwrap().clone();
        let base_path = entry.path();
        let clean_filepath = base_path.strip_prefix(&target_directory).unwrap();

        if clean_filepath != std::path::Path::new("") && entry.metadata().unwrap().is_dir() == false
        {
            println!("{:?}", clean_filepath);

            // create a byte stream for each object
            let body = aws_sdk_s3::primitives::ByteStream::from_path(base_path).await;
            // upload each object onto R2
            let key = String::from(clean_filepath.to_str().unwrap());
            println!(
                "Uploading to bucket {:?} -> {:?}",
                &bucket_name, clean_filepath
            );

            let client_copy = client.clone();
            let bucketname_copy = bucket_name.clone();
            upload_tasks.spawn(async move {
                client_copy
                    .put_object()
                    .bucket(bucketname_copy)
                    .key(key)
                    .body(body.unwrap())
                    .send()
                    .await
                    .unwrap()
            });
        }
    }

    while let Some(res) = upload_tasks.join_next().await {
        println!("Done -> {:?}", res);
    }
    Ok(())
}
