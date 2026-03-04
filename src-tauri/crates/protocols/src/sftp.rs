#![cfg(feature = "sftp")]
use super::{join_remote, ProtoError, ProtoResult, Protocol, RemoteEntry, split_dir_file};
use async_trait::async_trait;
use ssh2::{Session, Sftp};
use tempfile::NamedTempFile;
use std::{io::Write, net::TcpStream, path::{Path}, time::Duration};

pub struct SftpClient {
    #[allow(dead_code)]
    sess: Session,
    sftp: Sftp,
    root: String,
}

impl SftpClient {
    pub fn connect(
        host: &str,
        port: u16,
        user: &str,
        pass: Option<&str>,
        key_pem: Option<&[u8]>,
        root: Option<&str>,
    ) -> ProtoResult<Self> {
        let tcp = TcpStream::connect((host, port)).map_err(ProtoError::Io)?;
        tcp.set_read_timeout(Some(Duration::from_secs(30))).ok();

        
        let mut sess = Session::new()
            .map_err(|e| ProtoError::Other(format!("ssh2 session new: {e}")))?;
        sess.set_tcp_stream(tcp);
        sess.handshake().map_err(ProtoError::Ssh2)?;

        if let Some(p) = pass {
            sess.userauth_password(user, p).map_err(ProtoError::Ssh2)?;
        } else if let Some(pem) = key_pem {
            let mut tmp = NamedTempFile::new().map_err(ProtoError::Io)?;
            tmp.write_all(pem).map_err(ProtoError::Io)?;
            let path = tmp.into_temp_path();
            
            let path = path.to_path_buf();
            sess.userauth_pubkey_file(user, None, &path, None).map_err(ProtoError::Ssh2)?;
        } else {
            return Err(ProtoError::Other("no auth provided".into()));
        }

        let sftp = sess.sftp().map_err(ProtoError::Ssh2)?;
        let root = root.unwrap_or("").trim_matches('/').to_string();
        Ok(Self { sess, sftp, root })
    }

    fn rp(&self, p: &str) -> String {
        if self.root.is_empty() { p.to_string() } else { join_remote(&self.root, p) }
    }
}

#[async_trait]
impl Protocol for SftpClient {
    async fn mkdirs(&mut self, remote_dir: &str) -> ProtoResult<()> {
        let mut acc = String::new();
        for part in remote_dir.trim_matches('/').split('/') {
            acc = join_remote(&acc, part);
            let _ = self.sftp.mkdir(Path::new(&acc), 0o755); 
        }
        Ok(())
    }

    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let p = self.rp(remote_dir);
        let mut out = Vec::new();
        for (path, md) in self.sftp.readdir(Path::new(&p)).map_err(ProtoError::Ssh2)? {
            let file = path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();

            
            let is_dir = md.perm.map(|perm| (perm & 0o170000) == 0o040000).unwrap_or(false);

            
            let modified = md.mtime.and_then(|_secs| {
                
                
                
                None
            });

            out.push(RemoteEntry {
                path: join_remote(remote_dir, &file),
                size: md.size.map(|v| v as u64),
                is_dir,
                modified,
            });
        }
        Ok(out)
    }

    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let p = self.rp(remote_path);
        Ok(self.sftp.stat(Path::new(&p)).is_ok())
    }

    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let p = self.rp(remote_path);
        let _ = self.sftp.unlink(Path::new(&p));
        Ok(())
    }

    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let (dir, _file) = split_dir_file(remote_path);
        if !dir.is_empty() { self.mkdirs(&dir).await?; }

        let p = self.rp(remote_path);
        let mut w = self.sftp.create(Path::new(&p)).map_err(ProtoError::Ssh2)?;
        let mut r = std::fs::File::open(local_src).map_err(ProtoError::Io)?;
        std::io::copy(&mut r, &mut w).map_err(ProtoError::Io)?;
        Ok(())
    }

    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() {
            std::fs::create_dir_all(parent).map_err(ProtoError::Io)?;
        }
        let p = self.rp(remote_path);
        let mut r = self.sftp.open(Path::new(&p)).map_err(ProtoError::Ssh2)?;
        let mut w = std::fs::File::create(local_dst).map_err(ProtoError::Io)?;
        std::io::copy(&mut r, &mut w).map_err(ProtoError::Io)?;
        Ok(())
    }
}
