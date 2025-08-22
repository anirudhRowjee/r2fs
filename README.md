# R2FS

The goal of this project (for now) is to take a directory (with potentially nested subdirectories) on a local system, and mirror that exact directory onto R2 via their APIs.

The upload will happen to a pre-determined bucket.

## Step by step plan
1. Get a handle to all the files in the directory (`std::filesystem::recursive_directory_iterator`)
2. Use the R2 API to get all the files, or create a new namespace and reserve all the paths
3. Use the R2 API to upload all the files to R2 (possibly in parallel? with a worker pool?)

## Running the program

Assuming your .env file looks something like this, with your keys within the quotes:

```
ACCOUNT_ID=""
ACCESS_KEY_ID=""
ACCESS_KEY_SECRET=""
```

All you need to do is:

```
$ cargo build
$ cargo run -- --bucket-name <BUCKETNAME> --target-path <ABSOLUTE PATH TO TARGET FOLDER>
```