use std::{fs, path::PathBuf};
use anyhow::Result;
use dirs_next::data_dir;

pub fn init() -> Result<PathBuf> {
    init_logging()
}

pub fn init_logging() -> Result<PathBuf> {
    
    let base = data_dir()
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let log_dir = base.join("Nodus").join("logs");
    fs::create_dir_all(&log_dir)?;

    
    crate::sinks::init_file_logger(&log_dir, "nodus")?;

    Ok(log_dir)
}

