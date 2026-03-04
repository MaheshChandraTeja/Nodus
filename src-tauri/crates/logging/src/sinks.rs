use std::path::{Path, PathBuf};
use anyhow::{anyhow, Result};
use once_cell::sync::OnceCell;
use tracing_subscriber::{fmt, layer::SubscriberExt, EnvFilter, Registry};
use tracing_appender::rolling;

static INIT_GUARD: OnceCell<()> = OnceCell::new();

pub enum AuditLevel {
    INFO,
    TRACE,
}

pub fn init_file_logger(log_dir: &Path, app_name: &str) -> Result<()> {
    
    if INIT_GUARD.get().is_some() {
        return Ok(());
    }

    
    let file_appender = rolling::daily(log_dir, format!("{app_name}.log"));
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    
    Box::leak(Box::new(_guard));

    
    let env_filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new("info"))
        .map_err(|e| anyhow!("failed to create EnvFilter: {e}"))?;

    let stdout_layer = fmt::layer()
        .with_target(false)
        .with_thread_ids(false)
        .with_thread_names(false);

    let file_layer = fmt::layer()
        .with_ansi(false)
        .with_target(true)
        .with_thread_ids(false)
        .with_writer(non_blocking);

    let subscriber = Registry::default()
        .with(env_filter)
        .with(stdout_layer)
        .with(file_layer);

    tracing::subscriber::set_global_default(subscriber)
        .map_err(|e| anyhow!("failed to set global subscriber: {e}"))?;

    
    INIT_GUARD.set(()).ok();

    tracing::info!("logging initialized at {}", to_display_path(log_dir).display());
    Ok(())
}

fn to_display_path(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

pub async fn audit(level: AuditLevel, msg: impl Into<String>, ctx: Option<serde_json::Value>) {
    let msg = msg.into();
    match level {
        AuditLevel::INFO => {
            if let Some(ctx) = ctx {
                tracing::info!(target: "audit", message = %msg, context = ?ctx);
            } else {
                tracing::info!(target: "audit", message = %msg);
            }
        }
        AuditLevel::TRACE => {
            if let Some(ctx) = ctx {
                tracing::trace!(target: "audit", message = %msg, context = ?ctx);
            } else {
                tracing::trace!(target: "audit", message = %msg);
            }
        }
    }
}
