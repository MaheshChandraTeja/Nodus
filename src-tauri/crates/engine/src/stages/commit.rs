use crate::errors::*;
use crate::diff::Plan;
use nodus_protocols::Protocol;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommitPolicy {
    Mirror,           
    KeepOnDelete,     
    TrashOnDelete,    
}

#[derive(Debug, Clone)]
pub struct CommitContext<'a> {
    pub dest_kind: &'a str,          
    pub dest_root: Option<&'a std::path::Path>, 
    pub allow_delete: bool,          
    pub policy: CommitPolicy,
}

pub async fn apply_policy(
    plan: &Plan,
    dest: &mut dyn Protocol,
    ctx: &CommitContext<'_>,
) -> EngineResult<()> {

    
    for op in &plan.ops {
        if let crate::diff::PlanOp::Delete { rel } = op {
            match ctx.policy {
                CommitPolicy::KeepOnDelete => {
                    
                }
                CommitPolicy::Mirror => {
                    if ctx.allow_delete {
                        dest.delete(rel).await.ok();
                    }
                }
                CommitPolicy::TrashOnDelete => {
                    
                    if ctx.dest_kind == "local" {
                        if let Some(root) = ctx.dest_root {
                            let trash_root = root.join(".nodus_trash").join(chrono::Utc::now().format("%Y%m%d").to_string());
                            let dst = root.join(rel);
                            let trash_path = trash_root.join(rel);
                            if let Some(p) = trash_path.parent() {
                                std::fs::create_dir_all(p).ok();
                            }
                            let _ = std::fs::rename(&dst, &trash_path);
                        } else {
                            dest.delete(rel).await.ok();
                        }
                    } else {
                        
                        dest.delete(rel).await.ok();
                    }
                }
            }
        }
    }

    Ok(())
}

