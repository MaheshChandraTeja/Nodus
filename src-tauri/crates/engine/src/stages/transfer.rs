use crate::diff::{Plan, PlanOp};
use crate::errors::*;
use crate::stages::chunker::{Chunk, chunk_file};
use nodus_protocols::Protocol;
use serde::{Serialize, Deserialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileResult {
    pub rel: String,
    pub op: String,              
    pub bytes: u64,
    pub chunks: Vec<Chunk>,      
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferOutcome {
    pub files: Vec<FileResult>,
    pub bytes_moved: u64,
}

pub async fn execute_transfer(
    plan: &Plan,
    src_root: &Path,
    dest: &mut dyn Protocol,
    chunk_size: usize,
    allow_delete: bool,
) -> EngineResult<TransferOutcome> {

    let mut out = TransferOutcome { files: vec![], bytes_moved: 0 };

    for op in &plan.ops {
        match op {
            PlanOp::Copy { rel, .. } | PlanOp::Update { rel, .. } => {
                let src = src_root.join(rel);
                
                let (chunks, _file_hash, _size) = chunk_file(&src, chunk_size)
                    .map_err(|e| EngineError::Io(e))?;
                dest.put(&src, rel).await.map_err(|e| EngineError::Other(e.to_string()))?;
                let bytes = chunks.iter().map(|c| c.size).sum::<u64>();
                out.bytes_moved += bytes;
                out.files.push(FileResult { rel: rel.clone(), op: "write".into(), bytes, chunks });
            }
            PlanOp::Delete { rel } => {
                if allow_delete {
                    dest.delete(rel).await.ok();
                    out.files.push(FileResult { rel: rel.clone(), op: "delete".into(), bytes: 0, chunks: vec![] });
                } else {
                    out.files.push(FileResult { rel: rel.clone(), op: "skip".into(), bytes: 0, chunks: vec![] });
                }
            }
        }
    }

    Ok(out)
}

