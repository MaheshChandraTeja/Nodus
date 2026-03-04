








use anyhow::Result;
use once_cell::sync::OnceCell;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqliteSynchronous};
use std::path::PathBuf;


pub mod models;


pub mod queries;

static POOL: OnceCell<SqlitePool> = OnceCell::new();

fn base_dir() -> PathBuf {
    if let Ok(p) = std::env::var("NODUS_DATA_DIR") {
        return PathBuf::from(p);
    }
    let mut b = dirs_next::data_dir().unwrap_or_else(|| std::env::current_dir().unwrap());
    b.push("Nodus");
    b
}

fn db_path() -> PathBuf {
    let mut p = base_dir();
    p.push("nodus.sqlite");
    p
}

fn kv_path() -> PathBuf {
    let mut p = base_dir();
    p.push("nodus.kv");
    p
}











pub async fn init_once() -> anyhow::Result<()> {
    let b = base_dir();
    tokio::fs::create_dir_all(&b).await.ok();
    std::env::set_var("NODUS_DATA_DIR", &b);

    if POOL.get().is_none() {
        let sqlite_path = db_path();

        let opts = SqliteConnectOptions::new()
            .filename(&sqlite_path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal);

        let pool = SqlitePoolOptions::new()
            .max_connections(10)
            .connect_with(opts)
            .await?;

        run_migrations(&pool).await?;
        POOL.set(pool).ok();
    }
    Ok(())
}





pub fn pool() -> &'static SqlitePool {
    POOL.get().expect("nodus_db::init_once() not called")
}

async fn run_migrations(pool: &SqlitePool) -> Result<()> {
    sqlx::query("PRAGMA journal_mode = WAL;").execute(pool).await.ok();
    sqlx::query("PRAGMA synchronous = NORMAL;").execute(pool).await.ok();
    sqlx::query("PRAGMA foreign_keys = ON;").execute(pool).await.ok();

    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS endpoints (
          id TEXT PRIMARY KEY,
          name TEXT NOT NULL,
          kind TEXT NOT NULL,
          description TEXT,
          config TEXT NOT NULL,
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );
    "#).execute(pool).await?;

    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS jobs (
          id TEXT PRIMARY KEY,
          name TEXT NOT NULL,
          description TEXT,
          source TEXT NOT NULL,
          destination TEXT NOT NULL,
          enabled INTEGER NOT NULL DEFAULT 1,
          policy TEXT,
          schedule TEXT,
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL,
          FOREIGN KEY(source) REFERENCES endpoints(id) ON DELETE RESTRICT,
          FOREIGN KEY(destination) REFERENCES endpoints(id) ON DELETE RESTRICT
        );
    "#).execute(pool).await?;

    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS runs (
          id TEXT PRIMARY KEY,
          job_id TEXT NOT NULL,
          status TEXT NOT NULL,
          started_at TEXT,
          finished_at TEXT,
          stats TEXT,
          created_at TEXT NOT NULL,
          FOREIGN KEY(job_id) REFERENCES jobs(id) ON DELETE CASCADE
        );
    "#).execute(pool).await?;

    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS receipts (
          id TEXT PRIMARY KEY,
          run_id TEXT NOT NULL,
          merkle_root TEXT NOT NULL,
          manifest_hash TEXT NOT NULL,
          path TEXT,
          verified INTEGER NOT NULL DEFAULT 0,
          created_at TEXT NOT NULL,
          FOREIGN KEY(run_id) REFERENCES runs(id) ON DELETE CASCADE
        );
    "#).execute(pool).await?;

    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS objects (
          id TEXT PRIMARY KEY,
          job_id TEXT NOT NULL,
          rel TEXT NOT NULL,
          size INTEGER,
          mtime INTEGER,
          hash TEXT,
          attrs TEXT,
          updated_at TEXT NOT NULL,
          FOREIGN KEY(job_id) REFERENCES jobs(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_objects_job_rel ON objects(job_id, rel);
    "#).execute(pool).await?;

    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS scans (
          id TEXT PRIMARY KEY,
          job_id TEXT NOT NULL,
          objects_count INTEGER NOT NULL DEFAULT 0,
          created_at TEXT NOT NULL,
          FOREIGN KEY(job_id) REFERENCES jobs(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_scans_job_id ON scans(job_id);
        CREATE INDEX IF NOT EXISTS idx_scans_created_at ON scans(created_at);
    "#).execute(pool).await?;

    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS scan_objects (
          id TEXT PRIMARY KEY,
          scan_id TEXT NOT NULL,
          rel TEXT NOT NULL,
          size INTEGER,
          mtime INTEGER,
          hash TEXT,
          attrs TEXT,
          FOREIGN KEY(scan_id) REFERENCES scans(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_scan_objects_scan_rel ON scan_objects(scan_id, rel);
    "#).execute(pool).await?;

    Ok(())
}

pub fn open_kv() -> Result<redb::Database> {
    let path = kv_path();
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir).ok(); }
    let db = redb::Database::create(path)?;
    Ok(db)
}
