use nodus_engine::stages::chunker::chunk_file;
use std::fs;

#[test]
fn chunker_splits_and_hashes() {
    let td = tempfile::tempdir().unwrap();
    let f = td.path().join("big.bin");
    let data = vec![42u8; 1024 * 1024 + 123]; 
    fs::write(&f, &data).unwrap();

    let (chunks, file_hash, len) = chunk_file(&f, 512 * 1024).unwrap();
    assert_eq!(len as usize, data.len());
    assert!(chunks.len() >= 3);
    
    let h = blake3::hash(&data).to_hex().to_string();
    assert_eq!(h, file_hash);
}

