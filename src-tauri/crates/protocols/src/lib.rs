


use std::path::Path;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::task::JoinError;

pub mod local;
#[cfg(feature = "ftp")]
pub mod ftp;
#[cfg(feature = "ftps")]
pub mod ftps;
#[cfg(feature = "sftp")]
pub mod sftp;
#[cfg(feature = "scp")]
pub mod scp;
#[cfg(feature = "https")]
pub mod https;
#[cfg(feature = "webdav")]
pub mod webdav;

#[derive(Error, Debug)]
pub enum ProtoError {
    #[error("{0}")]
    Other(String),

    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),

    #[cfg(feature = "https")]
    #[error("HTTP: {0}")]
    Http(#[from] reqwest::Error),

    #[cfg(feature = "ftp")]
    #[error("FTP: {0}")]
    Ftp(#[from] suppaftp::FtpError),

    #[cfg(any(feature = "sftp", feature = "scp"))]
    #[error("ssh2 error: {0}")]
    Ssh2(#[from] ssh2::Error),
}

pub type ProtoResult<T> = Result<T, ProtoError>;

impl From<JoinError> for ProtoError {
    fn from(e: JoinError) -> Self {
        ProtoError::Other(e.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteEntry {
    pub path: String,
    pub size: Option<u64>,
    pub is_dir: bool,
    pub modified: Option<String>,
}

#[async_trait::async_trait]
pub trait Protocol: Send + Sync {
    async fn mkdirs(&mut self, remote_dir: &str) -> ProtoResult<()>;
    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>>;
    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool>;
    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()>;
    async fn put(&mut self, local_src: &std::path::Path, remote_path: &str) -> ProtoResult<()>;
    async fn get(&mut self, remote_path: &str, local_dst: &std::path::Path) -> ProtoResult<()>;
}





pub fn split_dir_file(remote_path: &str) -> (String, String) {
    let p = Path::new(remote_path);
    let file = p.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let dir = p.parent()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "".into());
    (dir, file)
}


pub fn join_remote(a: &str, b: &str) -> String {
    let mut out = String::with_capacity(a.len() + b.len() + 1);
    if !a.is_empty() {
        out.push_str(a.trim_end_matches('/'));
    }
    out.push('/');
    out.push_str(b.trim_start_matches('/'));
    out
}

