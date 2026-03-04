

use crate::errors::*;
use crate::InventoryItem;
use serde::{Serialize, Deserialize};
use std::collections::{HashMap, HashSet};

use nodus_db::pool; 



#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag="op", rename_all="snake_case")]
pub enum PlanOp {
    Copy { rel: String, size: i64, hash: String },
    Update { rel: String, size: i64, hash: String },
    Delete { rel: String }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub plan_id: String,
    pub ops: Vec<PlanOp>,
    pub files_total: usize,
    pub bytes_total: i64,
}

pub async fn diff_against_db(job_id: &str, scan: &[InventoryItem], allow_delete: bool) -> EngineResult<Plan> {
    
    
    let p = pool();
    let rows: Vec<(String, Option<i64>, Option<String>)> = sqlx::query_as(
        r#"
        SELECT rel, size, hash
        FROM objects
        WHERE job_id = ?
        ORDER BY rel
        "#
    )
    .bind(job_id)
    .fetch_all(p)
    .await
    .map_err(|e| EngineError::Db(e.to_string()))?;

    
    let mut map_old: HashMap<String, (String, i64)> = HashMap::new();
    for (rel, size_opt, hash_opt) in rows {
        if let (Some(sz), Some(h)) = (size_opt, hash_opt) {
            map_old.insert(rel, (h, sz));
        }
    }

    
    let mut ops = Vec::new();
    let mut bytes_total = 0_i64;

    let mut seen = HashSet::new();

    for it in scan {
        seen.insert(it.path_rel.clone());
        match map_old.get(&it.path_rel) {
            None => {
                
                ops.push(PlanOp::Copy { rel: it.path_rel.clone(), size: it.size, hash: it.hash.clone() });
                bytes_total += it.size;
            }
            Some((old_hash, _old_size)) => {
                if *old_hash != it.hash {
                    
                    ops.push(PlanOp::Update { rel: it.path_rel.clone(), size: it.size, hash: it.hash.clone() });
                    bytes_total += it.size;
                }
            }
        }
    }

    
    if allow_delete {
        for rel in map_old.keys() {
            if !seen.contains(rel) {
                ops.push(PlanOp::Delete { rel: rel.clone() });
            }
        }
    }

    Ok(Plan {
        plan_id: uuid::Uuid::new_v4().to_string(),
        files_total: ops.len(),
        bytes_total,
        ops
    })
}
