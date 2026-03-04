use nodus_protocols::{Protocol};
use nodus_protocols::local::Local;
use std::{fs, path::Path};

#[tokio::test]
async fn local_put_get_delete() {
    let td = tempfile::tempdir().unwrap();
    let src = td.path().join("src.txt");
    fs::write(&src, b"hello nodus").unwrap();

    let dest_root = tempfile::tempdir().unwrap();
    let mut p = Local::new(dest_root.path());

    p.put(&src, "folder/file.txt").await.unwrap();
    assert!(Path::new(&dest_root.path().join("folder/file.txt")).exists());

    let downloaded = td.path().join("dl.txt");
    p.get("folder/file.txt", &downloaded).await.unwrap();
    assert_eq!(fs::read(downloaded).unwrap(), b"hello nodus");

    p.delete("folder/file.txt").await.unwrap();
    assert!(!dest_root.path().join("folder/file.txt").exists());
}
