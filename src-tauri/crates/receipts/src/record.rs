use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::{fs, io::AsyncWriteExt};

use nodus_db::pool;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestChunk {
    pub index: u32,
    pub size: u64,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestFile {
    pub rel: String,
    pub size: u64,
    pub chunks: Vec<ManifestChunk>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ext: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accessed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferManifest {
    pub version: u32,
    pub job_id: String,
    pub run_id: String,
    pub src_root: String,
    pub dst_kind: String,
    pub created_at: String,
    pub chunk_size: u64,
    pub policy: serde_json::Value,
    pub files: Vec<ManifestFile>,
}

fn receipts_dir() -> PathBuf {
    if let Ok(p) = std::env::var("NODUS_DATA_DIR") {
        return PathBuf::from(p).join("receipts");
    }
    let mut base =
        dirs_next::data_dir().unwrap_or_else(|| std::env::current_dir().expect("cwd needed"));
    base.push("Nodus");
    base.push("receipts");
    base
}


async fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("json.tmp");
    let mut f = fs::File::create(&tmp)
        .await
        .with_context(|| format!("create tmp file {:?}", tmp))?;
    f.write_all(bytes)
        .await
        .with_context(|| format!("write tmp file {:?}", tmp))?;
    
    let _ = f.flush().await;
    drop(f);
    fs::rename(&tmp, path)
        .await
        .with_context(|| format!("rename {:?} -> {:?}", tmp, path))?;
    Ok(())
}



pub async fn save_manifest_and_receipt(
    manifest: &TransferManifest,
) -> Result<(PathBuf, String, String, String)> {
    
    let dir = receipts_dir().join(&manifest.run_id);
    fs::create_dir_all(&dir)
        .await
        .with_context(|| format!("create receipts dir {:?}", dir))?;

    
    let manifest_json =
        serde_json::to_vec_pretty(manifest).context("serialize manifest to JSON")?;
    let manifest_hash: String = nodus_crypto::checksum::blake3_bytes_hex(&manifest_json);

    
    let mut chunk_hashes = Vec::<String>::new();
    for f in &manifest.files {
        for c in &f.chunks {
            chunk_hashes.push(c.hash.clone());
        }
    }
    let merkle_root: String = nodus_crypto::merkle::merkle_root_hex(chunk_hashes);

    
    let path = dir.join("manifest.json");
    atomic_write(&path, &manifest_json).await?;
    let path_str: String = path.to_string_lossy().into_owned();

    
    let p = pool();

    
    let existing_id: Option<(String,)> = sqlx::query_as("SELECT id FROM receipts WHERE run_id = ? LIMIT 1")
        .bind(&manifest.run_id)
        .fetch_optional(p)
        .await
        .context("select existing receipt by run_id")?;

    if let Some((id,)) = existing_id {
        
        sqlx::query(
            "UPDATE receipts
             SET merkle_root = ?, manifest_hash = ?, path = ?, verified = 0
             WHERE id = ?",
        )
        .bind(&merkle_root)
        .bind(&manifest_hash)
        .bind(&path_str)
        .bind(&id)
        .execute(p)
        .await
        .context("update receipts row")?;
        Ok((path, merkle_root, manifest_hash, id))
    } else {
        
        let id = format!("receipts:{}", uuid::Uuid::new_v4());
        sqlx::query(
            "INSERT INTO receipts (id, run_id, merkle_root, manifest_hash, path, verified, created_at)
             VALUES (?, ?, ?, ?, ?, 0, ?)",
        )
        .bind(&id)
        .bind(&manifest.run_id)
        .bind(&merkle_root)
        .bind(&manifest_hash)
        .bind(&path_str)
        .bind(&manifest.created_at) 
        .execute(p)
        .await
        .context("insert receipts row")?;
        Ok((path, merkle_root, manifest_hash, id))
    }
}
