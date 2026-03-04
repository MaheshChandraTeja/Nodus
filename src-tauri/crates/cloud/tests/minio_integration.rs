
#[tokio::test]
#[ignore]
async fn s3_minio_put_exists_delete() {
    use nodus_cloud::{S3Proto};
    use nodus_cloud::s3::S3Config;
    use nodus_protocols::Protocol;
    let bucket = std::env::var("MINIO_BUCKET").unwrap_or("test".into());
    let region = "us-east-1";
    let ak = std::env::var("MINIO_ACCESS_KEY").unwrap_or("minioadmin".into());
    let sk = std::env::var("MINIO_SECRET_KEY").unwrap_or("minioadmin".into());
    let ep = std::env::var("MINIO_ENDPOINT").unwrap_or("http:
    let mut s3 = S3Proto::new(S3Config {
        bucket: &bucket, region, access_key: &ak, secret_key: &sk,
        endpoint: Some(&ep), prefix: Some("ci"), path_style: true,
    }).await.unwrap();

    let td = tempfile::tempdir().unwrap();
    let f = td.path().join("x.txt");
    std::fs::write(&f, b"hi").unwrap();
    s3.put(&f, "x.txt").await.unwrap();
    assert!(s3.exists("x.txt").await.unwrap());
    s3.delete("x.txt").await.unwrap();
}

