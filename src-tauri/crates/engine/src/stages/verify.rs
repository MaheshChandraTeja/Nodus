
use crate::errors::*;
use crate::stages::transfer::TransferOutcome;
use nodus_crypto::merkle::{build_receipt, MerkleReceipt};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct VerifyOutcome {
    pub receipt: MerkleReceipt,
}

pub async fn verify_and_record(
    _job_id: &str,           
    run_id: &str,
    transfer: &TransferOutcome,
) -> EngineResult<VerifyOutcome> {
    
    let total_chunks = transfer
        .files
        .iter()
        .map(|f| f.chunks.len())
        .sum::<usize>();

    if total_chunks == 0 {
        return Err(EngineError::Other(
            "verify_and_record: transfer contains no chunks".into(),
        ));
    }

    
    let mut all_chunks = Vec::with_capacity(total_chunks);
    for f in &transfer.files {
        for c in &f.chunks {
            
            all_chunks.push(c.hash.as_str());
        }
    }
    all_chunks.sort_unstable(); 

    
    let receipt = build_receipt(all_chunks.into_iter().map(|s| s.to_owned()).collect());

    
    let receipt_bytes = serde_json::to_vec(&receipt)
        .map_err(|e| EngineError::Other(format!("receipt serialization failed: {e}")))?;
    let checksum = nodus_crypto::checksum::blake3_bytes_hex(&receipt_bytes);

    nodus_db::queries::create_receipt(
        &format!("runs:{}", run_id),
        &receipt.root,
        &checksum,
        None, 
    )
    .await
    .map_err(|e| EngineError::Db(e.to_string()))?;

    Ok(VerifyOutcome { receipt })
}

