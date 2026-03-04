use blake3::Hasher;
use std::fs::File;
use std::io::{Read, BufReader};

pub fn blake3_file_hex(path: &std::path::Path) -> std::io::Result<String> {
    let f = File::open(path)?;
    let mut r = BufReader::new(f);
    let mut hasher = Hasher::new();
    let mut buf = [0u8; 1024 * 256];
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

pub fn blake3_bytes_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}
