use crate::errors::*;
use blake3::Hasher;
use ignore::WalkBuilder;
use serde::Serialize;
use std::{fs::File, io::{Read, BufReader}, path::{Path}, time::SystemTime};

#[derive(Clone, Debug, Serialize)]
pub struct InventoryItem {
    pub path_abs: String,
    pub path_rel: String,
    pub size: i64,
    pub mtime_iso: String,
    pub hash: String, 
}

#[derive(Clone)]
pub struct ScanProgress {
    pub files_done: u64,
    pub bytes_done: u64,
}

fn to_iso(st: SystemTime) -> String {
    let dt: chrono::DateTime<chrono::Utc> = st.into();
    dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

fn hash_file(p: &Path) -> EngineResult<(i64, String, SystemTime)> {
    let f = File::open(p)?;
    let meta = f.metadata()?;
    let size = meta.len() as i64;
    let mtime = meta.modified().unwrap_or_else(|_| SystemTime::now());
    let mut r = BufReader::new(f);
    let mut hasher = Hasher::new();
    let mut buf = [0u8; 1024 * 128];
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    Ok((size, hasher.finalize().to_hex().to_string(), mtime))
}


pub async fn scan_local_root(root: &Path) -> EngineResult<Vec<InventoryItem>> {
    let root = root.canonicalize()?;
    let mut out = Vec::with_capacity(1024);

    for dirent in WalkBuilder::new(&root).hidden(false).ignore(true).git_ignore(true).build() {
        let dirent = match dirent { Ok(d) => d, Err(_) => continue };
        let p = dirent.path();
        if p.is_dir() { continue; }
        let (size, hash, mtime) = hash_file(p)?;
        let path_abs = p.to_string_lossy().to_string();
        let path_rel = p.strip_prefix(&root).unwrap_or(p).to_string_lossy().to_string();
        out.push(InventoryItem {
            path_abs, path_rel, size, mtime_iso: to_iso(mtime), hash
        });
    }

    Ok(out)
}

