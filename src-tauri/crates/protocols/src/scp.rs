#![cfg(feature = "scp")]
use super::{ProtoError, ProtoResult, Protocol, RemoteEntry};
use async_trait::async_trait;
use ssh2::Session;
use tempfile::NamedTempFile;
use std::{io::Write, net::TcpStream, path::Path, time::Duration};

pub struct ScpClient {
    sess: Session,
    root: String,
}

impl ScpClient {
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

        if let Some(p) = pass { sess.userauth_password(user, p).map_err(ProtoError::Ssh2)?; } else if let Some(pem) = key_pem { let mut tmp = NamedTempFile::new().map_err(ProtoError::Io)?; tmp.write_all(pem).map_err(ProtoError::Io)?; let path = tmp.into_temp_path(); let path = path.to_path_buf(); sess.userauth_pubkey_file(user, None, &path, None).map_err(ProtoError::Ssh2)?; } else {
            return Err(ProtoError::Other("no auth provided".into()));
        }

        Ok(Self {
            sess,
            root: root.unwrap_or("").trim_matches('/').to_string(),
        })
    }

    fn rp(&self, p: &str) -> String {
        if self.root.is_empty() {
            p.to_string()
        } else {
            format!("{}/{}", self.root.trim_end_matches('/'), p.trim_start_matches('/'))
        }
    }
}

#[async_trait]
impl Protocol for ScpClient {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> {
        
        Ok(())
    }

    async fn list(&mut self, _remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        Err(ProtoError::Other("SCP does not support list".into()))
    }

    async fn exists(&mut self, _remote_path: &str) -> ProtoResult<bool> {
        Err(ProtoError::Other("SCP does not support exists".into()))
    }

    async fn delete(&mut self, _remote_path: &str) -> ProtoResult<()> {
        Err(ProtoError::Other("SCP does not support delete".into()))
    }

    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let p = self.rp(remote_path);
        let meta = std::fs::metadata(local_src).map_err(ProtoError::Io)?;
        let mut channel = self
            .sess
            .scp_send(Path::new(&p), 0o644, meta.len(), None)
            .map_err(ProtoError::Ssh2)?;
        let mut r = std::fs::File::open(local_src).map_err(ProtoError::Io)?;
        std::io::copy(&mut r, &mut channel).map_err(ProtoError::Io)?;
        Ok(())
    }

    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() {
            std::fs::create_dir_all(parent).map_err(ProtoError::Io)?;
        }
        let p = self.rp(remote_path);
        let (mut channel, _stat) = self.sess.scp_recv(Path::new(&p)).map_err(ProtoError::Ssh2)?;
        let mut w = std::fs::File::create(local_dst).map_err(ProtoError::Io)?;
        std::io::copy(&mut channel, &mut w).map_err(ProtoError::Io)?;
        Ok(())
    }
}

