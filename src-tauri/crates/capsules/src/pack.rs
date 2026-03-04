use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapsuleHeader {
    pub version: u32,
    pub job_id: String,
    pub run_id: String,
    pub src_root: String,
    pub policy: serde_json::Value,
    pub chunk_size: u64,
    pub manifest_path: String,
    pub merkle_root: String,
    pub manifest_hash: String,
}



pub fn pack_from_manifest(manifest_path: &Path, out_path: &Path) -> Result<CapsuleHeader> {
    
    let manifest_bytes = std::fs::read(manifest_path)?;
    let manifest: serde_json::Value = serde_json::from_slice(&manifest_bytes)?;
    let run_id = manifest.get("run_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let job_id = manifest.get("job_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let src_root = manifest.get("src_root").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let policy = manifest.get("policy").cloned().unwrap_or(serde_json::json!({}));
    let chunk_size = manifest.get("chunk_size").and_then(|v| v.as_u64()).unwrap_or(8 * 1024 * 1024);

    
    let mut hashes = Vec::<String>::new();
    if let Some(files) = manifest.get("files").and_then(|v| v.as_array()) {
        for f in files {
            if let Some(chs) = f.get("chunks").and_then(|v| v.as_array()) {
                for c in chs {
                    if let Some(h) = c.get("hash").and_then(|v| v.as_str()) {
                        hashes.push(h.to_string());
                    }
                }
            }
        }
    }
    let merkle_root = nodus_crypto::merkle::merkle_root_hex(hashes.clone());
    let manifest_hash = nodus_crypto::checksum::blake3_bytes_hex(&manifest_bytes);

    
    let fout = File::create(out_path)?;
    let mut enc = zstd::stream::write::Encoder::new(fout, 3)?;
    enc.window_log(22)?;
    let mut tar = tar::Builder::new(enc);

    
    tar.append_file("manifest.json", &mut File::open(manifest_path)?)?;

    
    let header = CapsuleHeader {
        version: 1,
        job_id,
        run_id,
        src_root,
        policy,
        chunk_size,
        manifest_path: "manifest.json".into(),
        merkle_root,
        manifest_hash,
    };
    let header_bytes = serde_json::to_vec_pretty(&header)?;
    let mut tmp = tempfile::NamedTempFile::new()?;
    tmp.write_all(&header_bytes)?;
    tmp.as_file_mut().flush()?;
    tmp.as_file_mut().seek(SeekFrom::Start(0))?;
    tar.append_file("header.json", tmp.as_file_mut())?;

    
    let unique: HashSet<String> = hashes.into_iter().collect();

    
    if let Some(files) = manifest.get("files").and_then(|v| v.as_array()) {
        for h in unique {
            'outer: for f in files {
                let rel = f.get("rel").and_then(|v| v.as_str()).unwrap_or("");
                let abs = Path::new(&header.src_root).join(rel);
                let mut rdr = std::fs::File::open(&abs)?;
                let mut buf = vec![0u8; header.chunk_size as usize];
                loop {
                    let n = Read::read(&mut rdr, &mut buf)?;
                    if n == 0 {
                        break;
                    }
                    let hh = nodus_crypto::checksum::blake3_bytes_hex(&buf[..n]);
                    if hh == h {
                        
                        let path = format!("chunks/{}", h);
                        let mut tmpc = tempfile::NamedTempFile::new()?;
                        tmpc.write_all(&buf[..n])?;
                        tmpc.as_file_mut().flush()?;
                        tmpc.as_file_mut().seek(SeekFrom::Start(0))?;
                        tar.append_file(&path, tmpc.as_file_mut())?;
                        break 'outer;
                    }
                }
            }
        }
    }

    
    let enc = tar.into_inner()?; 
    enc.finish()?;               

    Ok(header)
}

