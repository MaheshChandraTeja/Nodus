#![warn(missing_docs, rust_2018_idioms, unreachable_pub)]
#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]







use anyhow::Result;
use chrono::Utc;
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use rusqlite::{named_params, params, Connection};
use serde::Serialize;
use serde_json::Value as Json;
use std::{fs, path::PathBuf};


static CONN: OnceCell<Mutex<Connection>> = OnceCell::new();

static LOG_DIR: OnceCell<PathBuf> = OnceCell::new();

fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        r#"
        PRAGMA journal_mode=WAL;
        CREATE TABLE IF NOT EXISTS audit_logs (
          id      INTEGER PRIMARY KEY AUTOINCREMENT,
          ts      TEXT NOT NULL,
          level   TEXT NOT NULL,
          message TEXT NOT NULL,
          fields  TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_audit_ts        ON audit_logs(ts);
        CREATE INDEX IF NOT EXISTS idx_audit_level_ts  ON audit_logs(level, ts);
        "#,
    )?;
    Ok(())
}




pub fn init() -> Result<PathBuf> {
    
    let base = dirs_next::data_dir()
        .unwrap_or_else(|| std::env::current_dir().unwrap())
        .join("Nodus")
        .join("logs");

    fs::create_dir_all(&base)?;
    let db_path = base.join("audit.db");

    let conn = Connection::open(&db_path)?;
    migrate(&conn)?;
    CONN.set(Mutex::new(conn)).ok();
    LOG_DIR.set(base.clone()).ok();
    Ok(base)
}


pub fn logs_dir() -> Option<PathBuf> {
    LOG_DIR.get().cloned()
}


pub fn audit(level: &str, message: &str, fields: Json) -> Result<()> {
    if let Some(m) = CONN.get() {
        let conn = m.lock();
        conn.execute(
            "INSERT INTO audit_logs (ts, level, message, fields) VALUES (?1, ?2, ?3, ?4)",
            params![Utc::now().to_rfc3339(), level, message, fields.to_string()],
        )?;
    }
    Ok(())
}


#[derive(Serialize)]
pub struct AuditRow {
    
    pub id: i64,
    
    pub ts: String,
    
    pub level: String,
    
    pub message: String,
    
    pub fields: Json,
}




pub fn list(level: Option<&str>, q: Option<&str>, limit: i64) -> Result<Vec<AuditRow>> {
    let sql = r#"
        SELECT id, ts, level, message, fields
        FROM audit_logs
        WHERE (:level IS NULL OR level = :level)
          AND (:q IS NULL OR message LIKE :q OR fields LIKE :q)
        ORDER BY ts DESC
        LIMIT :limit
    "#;

    let mut out = Vec::new();
    if let Some(m) = CONN.get() {
        let conn = m.lock();
        let q_like = q.map(|s| format!("%{}%", s));
        let mut stmt = conn.prepare(sql)?;

        let mut rows = stmt.query(named_params! {
            ":level": level,
            ":q": q_like.as_deref(),
            ":limit": &limit,
        })?;

        while let Some(r) = rows.next()? {
            let fields_str: Option<String> = r.get(4)?;
            out.push(AuditRow {
                id: r.get(0)?,
                ts: r.get(1)?,
                level: r.get(2)?,
                message: r.get(3)?,
                fields: fields_str
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or_else(|| serde_json::json!({})),
            });
        }
    }
    Ok(out)
}


pub fn clear() -> Result<()> {
    if let Some(m) = CONN.get() {
        let conn = m.lock();
        conn.execute("DELETE FROM audit_logs", params![])?;
    }
    Ok(())
}




















#[macro_export]
macro_rules! audit_info {
    ($msg:expr, { $($tt:tt)* }) => {{
        let _ = $crate::audit("info", $msg, serde_json::json!({ $($tt)* }));
    }};
    ($msg:expr, $json:expr) => {{
        let _ = $crate::audit("info", $msg, $json);
    }};
}












#[macro_export]
macro_rules! audit_warn {
    ($msg:expr, { $($tt:tt)* }) => {{
        let _ = $crate::audit("warn", $msg, serde_json::json!({ $($tt)* }));
    }};
    ($msg:expr, $json:expr) => {{
        let _ = $crate::audit("warn", $msg, $json);
    }};
}













#[macro_export]
macro_rules! audit_error {
    ($msg:expr, { $($tt:tt)* }) => {{
        let _ = $crate::audit("error", $msg, serde_json::json!({ $($tt)* }));
    }};
    ($msg:expr, $json:expr) => {{
        let _ = $crate::audit("error", $msg, $json);
    }};
}
