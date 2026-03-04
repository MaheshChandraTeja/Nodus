use std::path::Path;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use suppaftp::FtpStream as ImplFtpStream;

use crate::{join_remote, ProtoError, ProtoResult, Protocol, RemoteEntry};

pub struct Ftp {
    inner: Arc<Mutex<ImplFtpStream>>,
}

impl Clone for Ftp {
    fn clone(&self) -> Self {
        Self { inner: Arc::clone(&self.inner) }
    }
}

impl Ftp {
    pub fn new(inner: ImplFtpStream) -> Self {
        Self { inner: Arc::new(Mutex::new(inner)) }
    }
}

#[async_trait]
impl Protocol for Ftp {
    async fn mkdirs(&mut self, remote_dir: &str) -> ProtoResult<()> {
        if remote_dir.trim().is_empty() {
            return Ok(());
        }
        let remote = remote_dir.to_string();
        tokio::task::spawn_blocking({
            let inner = self.inner.clone();
            move || -> Result<(), ProtoError> {
                let mut acc = String::new();
                for part in remote.split('/').filter(|s| !s.is_empty()) {
                    if !acc.is_empty() { acc.push('/'); }
                    acc.push_str(part);
                    let _ = inner.lock().unwrap().mkdir(&acc); 
                }
                Ok(())
            }
        }).await??; 
        Ok(())
    }

    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let remote = remote_dir.to_string();
        let names: Vec<String> = self.inner.lock().unwrap().nlst(Some(&remote))?;

        let entries: Vec<RemoteEntry> = names
            .into_iter()
            .map(|name| RemoteEntry {
                path: join_remote(&remote, &name),
                size: None,
                is_dir: false,
                modified: None,
            })
            .collect();

        Ok(entries)
    }

    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let p = remote_path.to_string();
        let ok = tokio::task::spawn_blocking({
            let inner = self.inner.clone();
            move || inner.lock().unwrap().size(&p).is_ok()
        }).await?;
        Ok(ok)
    }

    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let p = remote_path.to_string();
        tokio::task::spawn_blocking({
            let inner = self.inner.clone();
            move || -> Result<(), ProtoError> {
                let mut ftp = inner.lock().unwrap();
                if let Err(_e1) = ftp.rm(&p) {
                    if let Err(e2) = ftp.rmdir(&p) {   
                        return Err(ProtoError::from(e2)); 
                    }
                }
                Ok(())
            }
        }).await??;
        Ok(())
    }

    
    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let p_local  = local_src.to_path_buf();
        let p_remote = remote_path.to_string();

        tokio::task::spawn_blocking({
            let inner = self.inner.clone();
            move || -> Result<(), ProtoError> {
                let mut f = std::fs::File::open(&p_local)?;
                let mut guard = inner.lock().unwrap();
                guard.put_file(&p_remote, &mut f)?;
                Ok(())
            }
        }).await??;

        Ok(())
    }

    
    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        let p_remote = remote_path.to_string();
        let p_local  = local_dst.to_path_buf();

        let bytes: Vec<u8> = tokio::task::spawn_blocking({
            let inner = self.inner.clone();
            move || -> Result<Vec<u8>, ProtoError> {
                let mut ftp = inner.lock().unwrap();
                let buf = ftp.retr_as_buffer(&p_remote)?; 
                Ok(buf.into_inner())                     
            }
        }).await??;

        if let Some(parent) = p_local.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&p_local, &bytes).await?;
        Ok(())
    }
}

