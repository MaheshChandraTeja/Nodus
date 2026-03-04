use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use serde_json::Value;
use nodus_db::pool;

#[derive(Debug, Clone, Deserialize)]
pub struct EffectivePolicy {
    pub mode: String,
    pub no_delete_on_source_delete: bool,
    pub trash_on_delete: bool,
    pub checksum: String,
    pub filters: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize)]
struct PolicyInput {
    mode: Option<String>,
    no_delete_on_source_delete: Option<bool>,
    trash_on_delete: Option<bool>,
    checksum: Option<String>,
    filters: Option<Value>,
}

fn default_policy() -> EffectivePolicy {
    EffectivePolicy {
        mode: "mirror".into(),
        no_delete_on_source_delete: false,
        trash_on_delete: true,
        checksum: "blake3".into(),
        filters: serde_json::json!({ "include": ["**/*"], "exclude": [] }),
    }
}

fn looks_like_json(s: &str) -> bool {
    let t = s.trim_start();
    t.starts_with('{') || t.starts_with('[')
}

fn normalize_policy(input: PolicyInput) -> EffectivePolicy {
    let mut d = default_policy();
    if let Some(v) = input.mode { d.mode = v; }
    if let Some(v) = input.no_delete_on_source_delete { d.no_delete_on_source_delete = v; }
    if let Some(v) = input.trash_on_delete { d.trash_on_delete = v; }
    if let Some(v) = input.checksum { d.checksum = v; }
    if let Some(v) = input.filters {
        if !v.is_null() { d.filters = v; }
    }
    d
}

pub async fn load_policy_for_job(job_id: &str) -> Result<EffectivePolicy> {
    let p = pool();

    
    let row: Option<(Option<String>,)> = sqlx::query_as(
        "SELECT policy FROM jobs WHERE id = ? LIMIT 1"
    )
    .bind(job_id)
    .fetch_optional(p)
    .await
    .context("select policy for job")?;

    let Some((policy_json_opt,)) = row else {
        return Err(anyhow!("policy not found for job {job_id}"));
    };

    let policy_raw = policy_json_opt.unwrap_or_default();
    let trimmed = policy_raw.trim();
    if trimmed.is_empty() {
        return Ok(default_policy());
    }

    if looks_like_json(trimmed) {
        let v: Value = serde_json::from_str(trimmed)
            .with_context(|| format!("parse policy JSON for job {job_id}"))?;
        let input: PolicyInput = serde_json::from_value(v)
            .with_context(|| format!("normalize policy JSON for job {job_id}"))?;
        return Ok(normalize_policy(input));
    }

    
    #[derive(sqlx::FromRow)]
    struct PolicyRow {
        mode: Option<String>,
        no_delete_on_source_delete: Option<i64>,
        trash_on_delete: Option<i64>,
        checksum: Option<String>,
        filters: Option<String>,
    }

    let prow: Option<PolicyRow> = sqlx::query_as(
        "SELECT mode, no_delete_on_source_delete, trash_on_delete, checksum, filters FROM policies WHERE id = ? LIMIT 1",
    )
    .bind(trimmed)
    .fetch_optional(p)
    .await
    .context("select policy by id")?;

    let Some(prow) = prow else {
        return Err(anyhow!("policy id '{}' not found for job {}", trimmed, job_id));
    };

    let filters = prow
        .filters
        .and_then(|f| serde_json::from_str::<Value>(&f).ok())
        .unwrap_or_else(|| default_policy().filters);

    Ok(EffectivePolicy {
        mode: prow.mode.unwrap_or_else(|| default_policy().mode),
        no_delete_on_source_delete: prow.no_delete_on_source_delete.unwrap_or(0) != 0,
        trash_on_delete: prow.trash_on_delete.unwrap_or(1) != 0,
        checksum: prow.checksum.unwrap_or_else(|| default_policy().checksum),
        filters,
    })
}
