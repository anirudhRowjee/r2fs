use aws_config::SdkConfig;
use aws_sdk_s3 as s3;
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

    println!("Printing out all files that we need to upload -> ");
    for entry in target_iterator {
        let entry = entry.unwrap();
        let clean_filepath = entry.path().strip_prefix(&target_directory).unwrap();
        if clean_filepath != std::path::Path::new("") && entry.metadata().unwrap().is_dir() == false
        {
            println!("{:?}", clean_filepath);

            // create a byte stream for each object
            let body = aws_sdk_s3::primitives::ByteStream::from_path(entry.path()).await;
            // upload each object onto R2
            let key = clean_filepath.to_str().unwrap();
            println!(
                "Uploading to bucket {:?} -> {:?}",
                bucket_name, clean_filepath
            );
            client
                .put_object()
                .bucket(&bucket_name)
                .key(key)
                .body(body.unwrap())
                .send()
                .await
                .unwrap();
        }
    }

    Ok(())
}
