use std::io::Write;
use anyhow::Result;
use nodus_protocols::Protocol;
use std::{fs::File, io::Read, path::{Path, PathBuf}};
use tar::Archive;
use zstd::stream::read::Decoder as ZstdDecoder;





pub async fn apply_capsule(ndc_path: &Path, dest: &mut dyn Protocol) -> Result<()> {
    let file = File::open(ndc_path)?;
    let z = ZstdDecoder::new(file)?;
    let mut ar = Archive::new(z);

    
    let mut header_json = None::<serde_json::Value>;
    let mut manifest_json = None::<serde_json::Value>;

    for entry in ar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        if path == PathBuf::from("header.json") {
            let mut s = String::new();
            entry.read_to_string(&mut s)?;
            header_json = serde_json::from_str(&s).ok();
        } else if path == PathBuf::from("manifest.json") {
            let mut s = String::new();
            entry.read_to_string(&mut s)?;
            manifest_json = serde_json::from_str(&s).ok();
        }
    }

    let header = header_json.ok_or_else(|| anyhow::anyhow!("missing header.json"))?;
    let manifest = manifest_json.ok_or_else(|| anyhow::anyhow!("missing manifest.json"))?;

    
    let mh = serde_json::to_vec_pretty(&manifest)?;
    let expect_mhash = header.get("manifest_hash").and_then(|v| v.as_str()).unwrap_or_default();
    let got_mhash = nodus_crypto::checksum::blake3_bytes_hex(&mh);
    anyhow::ensure!(got_mhash == expect_mhash, "manifest hash mismatch");

    let mut z = ZstdDecoder::new(File::open(ndc_path)?)?;
    let mut ar = Archive::new(&mut z);

    
    if let Some(files) = manifest.get("files").and_then(|v| v.as_array()) {
        for f in files {
            let rel = f.get("rel").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let chunks = f.get("chunks").and_then(|v| v.as_array()).ok_or_else(|| anyhow::anyhow!("bad chunks"))?;

            
            let mut tmpf = tempfile::NamedTempFile::new()?;
            for c in chunks {
                let h = c.get("hash").and_then(|v| v.as_str()).unwrap_or("");
                let chunk_path = PathBuf::from(format!("chunks/{}", h));
                let mut found = false;
                for e in ar.entries()? {
                    let mut e = e?;
                    if e.path()? == chunk_path {
                        let mut buf = Vec::<u8>::new();
                        e.read_to_end(&mut buf)?;
                        use std::io::Write;
                        tmpf.write_all(&buf)?;
                        found = true;
                        break;
                    }
                }
                anyhow::ensure!(found, "missing chunk {h}");
            }
            tmpf.flush()?;

            
            dest.put(tmpf.path(), &rel).await.map_err(|e| anyhow::anyhow!(e.to_string()))?;
        }
    }
    Ok(())
}

