use serde::{Serialize, Deserialize};
use std::{fs::File, io::{Read, BufReader}, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub index: u32,
    pub size: u64,
    pub hash: String, 
}

pub fn chunk_file(path: &Path, chunk_bytes: usize) -> std::io::Result<(Vec<Chunk>, String, u64)> {
    let f = File::open(path)?;
    let meta = f.metadata()?;
    let len = meta.len();
    let mut r = BufReader::new(f);
    let mut file_hasher = blake3::Hasher::new();

    let mut chunks = Vec::<Chunk>::new();
    let mut buf = vec![0u8; chunk_bytes];
    let mut idx = 0u32;

    loop {
        let n = r.read(&mut buf)?;
        if n == 0 { break; }
        file_hasher.update(&buf[..n]);
        let h = blake3::hash(&buf[..n]).to_hex().to_string();
        chunks.push(Chunk { index: idx, size: n as u64, hash: h });
        idx += 1;
    }

    Ok((chunks, file_hasher.finalize().to_hex().to_string(), len))
}

