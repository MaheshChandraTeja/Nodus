








use crate::pool;
use crate::models::*;
use anyhow::{anyhow, Result};
use chrono::{SecondsFormat, Utc};
use serde_json::{Map, Value};
use sqlx::{Arguments, Column, Row, Sqlite, Type, Encode};
use sqlx::sqlite::{SqliteArguments, SqliteRow};


fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

#[derive(sqlx::FromRow)]
struct _Rowx {
    src_config: Option<String>,
    dest_kind: String,
    dest_config: String,
}





pub async fn endpoint_create_or_update(mut ep: Endpoint) -> Result<Endpoint> {
    let p = pool();
    let ts = now();
    ep.updated_at = ts.clone();

    let rows = sqlx::query(
        "UPDATE endpoints SET name=?, kind=?, description=?, config=?, updated_at=? WHERE id=?",
    )
    .bind(&ep.name)
    .bind(&ep.kind)
    .bind(&ep.description)
    .bind(&ep.config)
    .bind(&ep.updated_at)
    .bind(&ep.id)
    .execute(p)
    .await?;

    if rows.rows_affected() == 0 {
        if ep.created_at.is_empty() {
            ep.created_at = ts;
        }
        sqlx::query(
            "INSERT INTO endpoints (id, name, kind, description, config, created_at, updated_at)
             VALUES (?,?,?,?,?,?,?)",
        )
        .bind(&ep.id)
        .bind(&ep.name)
        .bind(&ep.kind)
        .bind(&ep.description)
        .bind(&ep.config)
        .bind(&ep.created_at)
        .bind(&ep.updated_at)
        .execute(p)
        .await?;
    }

    endpoint_get(&ep.id).await
}


pub async fn endpoint_get(id: &str) -> Result<Endpoint> {
    let p = pool();
    let ep: Endpoint = sqlx::query_as("SELECT * FROM endpoints WHERE id=? LIMIT 1")
        .bind(id)
        .fetch_one(p)
        .await?;
    Ok(ep)
}


pub async fn endpoints_list() -> Result<Vec<Endpoint>> {
    let p = pool();
    let v: Vec<Endpoint> =
        sqlx::query_as("SELECT * FROM endpoints ORDER BY updated_at DESC").fetch_all(p).await?;
    Ok(v)
}


pub async fn job_get(id: &str) -> Result<Job> {
    let p = pool();
    let j: Job = sqlx::query_as("SELECT * FROM jobs WHERE id=? LIMIT 1")
        .bind(id)
        .fetch_one(p)
        .await?;
    Ok(j)
}


pub async fn jobs_list() -> Result<Vec<Job>> {
    let p = pool();
    let v: Vec<Job> = sqlx::query_as("SELECT * FROM jobs ORDER BY updated_at DESC")
        .fetch_all(p)
        .await?;
    Ok(v)
}





pub async fn job_create_or_update(mut job: Job) -> Result<Job> {
    let p = pool();
    let ts = now();
    job.updated_at = ts.clone();

    let rows = sqlx::query(
        "UPDATE jobs
         SET name=?, description=?, source=?, destination=?, enabled=?, policy=?, schedule=?, updated_at=?
         WHERE id=?",
    )
    .bind(&job.name)
    .bind(&job.description)
    .bind(&job.source)
    .bind(&job.destination)
    .bind(job.enabled)
    .bind(&job.policy)
    .bind(&job.schedule)
    .bind(&job.updated_at)
    .bind(&job.id)
    .execute(p)
    .await?;

    if rows.rows_affected() == 0 {
        if job.created_at.is_empty() {
            job.created_at = ts;
        }
        sqlx::query(
            "INSERT INTO jobs
             (id, name, description, source, destination, enabled, policy, schedule, created_at, updated_at)
             VALUES (?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(&job.id)
        .bind(&job.name)
        .bind(&job.description)
        .bind(&job.source)
        .bind(&job.destination)
        .bind(job.enabled)
        .bind(&job.policy)
        .bind(&job.schedule)
        .bind(&job.created_at)
        .bind(&job.updated_at)
        .execute(p)
        .await?;
    }

    job_get(&job.id).await
}


pub struct JobEndpoints {
    
    pub src_path: String,
    
    pub dest_kind: String,
    
    pub dest_config: serde_json::Value,
}




pub async fn resolve_job_endpoints(job_id: &str) -> Result<JobEndpoints> {
    let p = pool();

    #[derive(sqlx::FromRow)]
    struct Rowx {
        src_config: Option<String>,
        dest_kind: String,
        dest_config: String,
    }

    let row: Rowx = sqlx::query_as(
        r#"
        SELECT s.config AS src_config, d.kind AS dest_kind, d.config AS dest_config
        FROM jobs j
        JOIN endpoints s ON s.id = j.source
        JOIN endpoints d ON d.id = j.destination
        WHERE j.id = ? LIMIT 1
        "#,
    )
    .bind(job_id)
    .fetch_one(p)
    .await?;

    let src_cfg: Value =
        serde_json::from_str(&row.src_config.unwrap_or_else(|| "{}".into()))?;
    let src_path = src_cfg
        .get("path")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("job.source endpoint must be kind=local and include a 'path'"))?
        .to_string();

    let dest_cfg_v: Value = serde_json::from_str(&row.dest_config)?;
    Ok(JobEndpoints {
        src_path,
        dest_kind: row.dest_kind,
        dest_config: dest_cfg_v,
    })
}


pub async fn run_create(id: &str, job_id: &str, status: &str) -> Result<()> {
    let p = pool();
    let ts = now();
    sqlx::query("INSERT INTO runs (id, job_id, status, started_at, created_at) VALUES (?,?,?,?,?)")
        .bind(id)
        .bind(job_id)
        .bind(status)
        .bind(ts.clone())
        .bind(ts)
        .execute(p)
        .await?;
    Ok(())
}


pub async fn run_update_status(id: &str, status: &str) -> Result<()> {
    let p = pool();
    let ts = now();
    sqlx::query("UPDATE runs SET status=?, finished_at=? WHERE id=?")
        .bind(status)
        .bind(ts)
        .bind(id)
        .execute(p)
        .await?;
    Ok(())
}


pub async fn create_receipt(
    run_id: &str,
    merkle_root: &str,
    manifest_hash: &str,
    manifest_path: Option<&str>,
) -> Result<Receipt> {
    let p = pool();
    let id = format!("receipts:{}", uuid::Uuid::new_v4());
    let ts = now();
    sqlx::query(
        "INSERT INTO receipts (id, run_id, merkle_root, manifest_hash, path, verified, created_at)
         VALUES (?,?,?,?,?,?,?)",
    )
    .bind(&id)
    .bind(run_id)
    .bind(merkle_root)
    .bind(manifest_hash)
    .bind(manifest_path)
    .bind(0_i64)
    .bind(ts)
    .execute(p)
    .await?;
    receipt_get(&id).await
}


pub async fn receipt_get(id: &str) -> Result<Receipt> {
    let p = pool();
    let r: Receipt = sqlx::query_as("SELECT * FROM receipts WHERE id=? LIMIT 1")
        .bind(id)
        .fetch_one(p)
        .await?;
    Ok(r)
}


pub async fn receipt_set_verified(id: &str, verified: bool) -> Result<()> {
    let p = pool();
    sqlx::query("UPDATE receipts SET verified=? WHERE id=?")
        .bind(if verified { 1_i64 } else { 0_i64 })
        .bind(id)
        .execute(p)
        .await?;
    Ok(())
}


pub async fn receipts_list(limit: i64) -> Result<Vec<Receipt>> {
    let p = pool();
    let v: Vec<Receipt> =
        sqlx::query_as("SELECT * FROM receipts ORDER BY created_at DESC LIMIT ?")
            .bind(limit)
            .fetch_all(p)
            .await?;
    Ok(v)
}


pub async fn object_upsert(row: &ObjectRow) -> Result<()> {
    let p = pool();
    let ts = &row.updated_at;
    let affected = sqlx::query(
        "UPDATE objects
         SET job_id=?, rel=?, size=?, mtime=?, hash=?, attrs=?, updated_at=?
         WHERE id=?",
    )
    .bind(&row.job_id)
    .bind(&row.rel)
    .bind(&row.size)
    .bind(&row.mtime)
    .bind(&row.hash)
    .bind(&row.attrs)
    .bind(ts)
    .bind(&row.id)
    .execute(p)
    .await?
    .rows_affected();

    if affected == 0 {
        sqlx::query(
            "INSERT INTO objects (id, job_id, rel, size, mtime, hash, attrs, updated_at)
             VALUES (?,?,?,?,?,?,?,?)",
        )
        .bind(&row.id)
        .bind(&row.job_id)
        .bind(&row.rel)
        .bind(&row.size)
        .bind(&row.mtime)
        .bind(&row.hash)
        .bind(&row.attrs)
        .bind(ts)
        .execute(p)
        .await?;
    }
    Ok(())
}


pub async fn scan_create(scan_id: &str, job_id: &str, objects_count: i64) -> Result<()> {
    let p = pool();
    let ts = now();
    sqlx::query(
        "INSERT INTO scans (id, job_id, objects_count, created_at) VALUES (?,?,?,?)",
    )
    .bind(scan_id)
    .bind(job_id)
    .bind(objects_count)
    .bind(ts)
    .execute(p)
    .await?;
    Ok(())
}


pub async fn scan_object_insert(
    scan_id: &str,
    rel: &str,
    size: Option<i64>,
    mtime: Option<i64>,
    hash: Option<&str>,
    attrs: Option<&str>,
) -> Result<()> {
    let p = pool();
    let id = format!("scan_objects:{}:{}", scan_id, rel);
    sqlx::query(
        "INSERT INTO scan_objects (id, scan_id, rel, size, mtime, hash, attrs)
         VALUES (?,?,?,?,?,?,?)",
    )
    .bind(&id)
    .bind(scan_id)
    .bind(rel)
    .bind(size)
    .bind(mtime)
    .bind(hash)
    .bind(attrs)
    .execute(p)
    .await?;
    Ok(())
}


pub async fn objects_for_job(job_id: &str) -> Result<Vec<ObjectRow>> {
    let p = pool();
    let v: Vec<ObjectRow> = sqlx::query_as("SELECT * FROM objects WHERE job_id=? ORDER BY rel")
        .bind(job_id)
        .fetch_all(p)
        .await?;
    Ok(v)
}


fn row_to_json(row: &SqliteRow) -> Value {
    let mut obj = Map::new();

    for col in row.columns() {
        let idx = col.ordinal();
        let name = col.name();

        let val = if let Ok(v) = row.try_get::<Option<i64>, _>(idx) {
            match v { Some(i) => Value::from(i), None => Value::Null }
        } else if let Ok(v) = row.try_get::<Option<f64>, _>(idx) {
            match v { Some(f) => Value::from(f), None => Value::Null }
        } else if let Ok(v) = row.try_get::<Option<String>, _>(idx) {
            match v { Some(s) => Value::String(s), None => Value::Null }
        } else if let Ok(v) = row.try_get::<Option<Vec<u8>>, _>(idx) {
            match v {
                Some(bytes) => Value::Array(bytes.into_iter().map(Value::from).collect()),
                None => Value::Null,
            }
        } else {
            Value::Null
        };

        obj.insert(name.to_string(), val);
    }

    Value::Object(obj)
}














pub async fn db_query(sql: &str, vars: Option<&Value>) -> Result<Value> {
    let p = pool();

    
    if let Some(out) = try_handle_create_content(sql, vars).await? {
        return Ok(out);
    }

    
    let mut args = SqliteArguments::default();
    if let Some(Value::Array(arr)) = vars {
        for v in arr {
            bind_json_arg(&mut args, v)?;
        }
    }

    let trimmed = sql.trim();
    let lower = trimmed.chars().take(16).collect::<String>().to_ascii_lowercase();

    let is_query = lower.starts_with("select")
        || lower.starts_with("pragma")
        || lower.starts_with("with")
        || lower.starts_with("explain");

    if is_query {
        let rows: Vec<SqliteRow> = sqlx::query_with(trimmed, args).fetch_all(p).await?;
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            out.push(row_to_json(&row));
        }
        Ok(Value::Array(out))
    } else {
        let res = sqlx::query_with(trimmed, args).execute(p).await?;
        Ok(serde_json::json!({ "rowsAffected": res.rows_affected() }))
    }
}

fn bind_json_arg<'a>(args: &mut SqliteArguments<'a>, v: &Value) -> Result<()> {
    match v {
        Value::Null => {
            add_arg(args, Option::<i64>::None)?;
        }
        Value::Bool(b) => {
            add_arg(args, *b as i64)?;
        }
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                add_arg(args, i)?;
            } else if let Some(u) = n.as_u64() {
                add_arg(args, u as i64)?;
            } else if let Some(f) = n.as_f64() {
                add_arg(args, f)?;
            } else {
                add_arg(args, n.to_string())?;
            }
        }
        Value::String(s) => {
            add_arg(args, s.clone())?;
        }
        Value::Array(_) | Value::Object(_) => {
            add_arg(args, v.to_string())?;
        }
    }
    Ok(())
}







fn add_arg<'a, T>(args: &mut SqliteArguments<'a>, v: T) -> Result<()>
where
    T: Encode<'a, Sqlite> + Type<Sqlite> + 'a,
{
    args.add(v).map_err(|e| anyhow!(e.to_string()))
}




async fn try_handle_create_content(sql: &str, vars: Option<&Value>) -> Result<Option<Value>> {
    let s = sql.trim();
    let s_lower = s.to_ascii_lowercase();

    
    
    if !s_lower.starts_with("create ") || !s_lower.contains(" content $data") {
        return Ok(None);
    }

    
    let after_create = s["create".len()..].trim_start();
    let parts: Vec<&str> = after_create.split_whitespace().collect();
    if parts.len() < 2 {
        return Err(anyhow!("CREATE … CONTENT requires a table name"));
    }
    let table = parts[0];

    
    let want_return_all = s_lower.ends_with(" return *") || s_lower.ends_with(" return *;");

    
    let data_obj = match vars {
        Some(Value::Object(v)) => v.get("data"),
        _ => None,
    }
    .ok_or_else(|| anyhow!("vars must be an object with key 'data'"))?;

    let data = match data_obj {
        Value::Object(m) => m,
        _ => return Err(anyhow!("$data must be a JSON object")),
    };

    
    let mut cols: Vec<String> = data.keys().cloned().collect();
    let mut vals: Vec<Value> = data.values().cloned().collect();

    
    
    if !cols.iter().any(|c| c == "created_at") {
        cols.push("created_at".into());
        vals.push(Value::String(now()));
    }
    if !cols.iter().any(|c| c == "updated_at") {
        cols.push("updated_at".into());
        vals.push(Value::String(now()));
    }

    let placeholders = (0..cols.len()).map(|_| "?").collect::<Vec<_>>().join(",");
    let sql_ins = format!(
        "INSERT INTO {} ({}) VALUES ({})",
        table,
        cols.join(","),
        placeholders
    );

    let p = pool();
    let mut args = SqliteArguments::default();
    for v in &vals {
        let _ = bind_json_arg(&mut args, v);
    }
    let res = sqlx::query_with(&sql_ins, args).execute(p).await?;

    if want_return_all {
        
        if let Some(Value::String(id)) = data.get("id") {
            let sql_sel = format!("SELECT * FROM {} WHERE id=? LIMIT 1", table);
            let row: SqliteRow = sqlx::query(&sql_sel).bind(id).fetch_one(p).await?;
            return Ok(Some(row_to_json(&row)));
        } else if res.last_insert_rowid() != 0 {
            let sql_sel = format!("SELECT * FROM {} WHERE rowid=? LIMIT 1", table);
            let row: SqliteRow = sqlx::query(&sql_sel)
                .bind(res.last_insert_rowid())
                .fetch_one(p)
                .await?;
            return Ok(Some(row_to_json(&row)));
        }
    }

    Ok(Some(serde_json::json!({ "rowsAffected": res.rows_affected() })))
}





pub async fn ensure_schema() -> Result<()> {
    let p = pool();

    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS policies (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL DEFAULT 'Policy',
            mode TEXT NOT NULL,
            no_delete_on_source_delete INTEGER NOT NULL DEFAULT 0,
            trash_on_delete           INTEGER NOT NULL DEFAULT 0,
            checksum TEXT NOT NULL,
            filters  TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#,
    )
    .execute(p)
    .await?;

    #[derive(sqlx::FromRow)]
    struct ColInfo { name: String }
    let cols: Vec<ColInfo> = sqlx::query_as("PRAGMA table_info(policies)")
        .fetch_all(p)
        .await?;
    if !cols.iter().any(|c| c.name == "name") {
        sqlx::query("ALTER TABLE policies ADD COLUMN name TEXT NOT NULL DEFAULT 'Policy'")
            .execute(p)
            .await?;
    }

    sqlx::query(
        r#"CREATE INDEX IF NOT EXISTS idx_policies_updated_at ON policies(updated_at)"#,
    )
    .execute(p)
    .await?;

    Ok(())
}
