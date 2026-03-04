use crate::{scan::scan_local_root, diff::{diff_against_db, Plan}, policies::{load_policy_for_job}};
use crate::errors::*;

pub async fn build_plan_for_job(job_id: &str, src_local_path: &std::path::Path) -> EngineResult<(Plan, bool)> {
    let inv = scan_local_root(src_local_path).await?;
    let policy = load_policy_for_job(job_id).await.map_err(|e| EngineError::Db(e.to_string()))?;
    let allow_delete = !policy.no_delete_on_source_delete;
    let plan = diff_against_db(job_id, &inv, allow_delete).await?;
    Ok((plan, allow_delete))
}
