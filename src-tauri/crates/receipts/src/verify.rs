use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use tokio::fs;

use nodus_db::pool;

#[derive(Debug, sqlx::FromRow)]
struct ReceiptRow {
    id: String,
    path: Option<String>,
    merkle_root: String,
    manifest_hash: String,
}

#[derive(Debug, Deserialize)]
struct ManifestLite {
    files: Vec<ManifestLiteFile>,
}
#[derive(Debug, Deserialize)]
struct ManifestLiteFile {
    chunks: Vec<ManifestLiteChunk>,
}
#[derive(Debug, Deserialize)]
struct ManifestLiteChunk {
    hash: String,
}

pub async fn verify_receipt(receipt_id: &str) -> Result<bool> {
    nodus_db::init_once().await?;

    
    let p = pool();
    let rec: Option<ReceiptRow> = sqlx::query_as::<_, ReceiptRow>(
        "SELECT id, path, merkle_root, manifest_hash FROM receipts WHERE id = ? LIMIT 1",
    )
    .bind(receipt_id)
    .fetch_optional(p)
    .await
    .context("select receipt by id")?;

    let Some(r) = rec else { return Err(anyhow!("receipt not found")); };

    
    let path = r
        .path
        .clone()
        .ok_or_else(|| anyhow!("receipt has no manifest path"))?;
    let bytes = fs::read(&path)
        .await
        .with_context(|| format!("read manifest file at {}", path))?;

    
    let got_manifest_hash = nodus_crypto::checksum::blake3_bytes_hex(&bytes);
    if got_manifest_hash != r.manifest_hash {
        
        return Ok(false);
    }

    
    let mf: ManifestLite =
        serde_json::from_slice(&bytes).context("parse manifest json for merkle verification")?;
    let mut all = Vec::<String>::new();
    for f in mf.files {
        for c in f.chunks {
            all.push(c.hash);
        }
    }
    let got_root = nodus_crypto::merkle::merkle_root_hex(all);
    let ok = got_root == r.merkle_root;

    
    if ok {
        sqlx::query("UPDATE receipts SET verified = 1 WHERE id = ?")
            .bind(&r.id)
            .execute(p)
            .await
            .context("update receipts.verified")?;
    }

    Ok(ok)
}
