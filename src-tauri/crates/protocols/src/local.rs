use super::{join_remote, split_dir_file, ProtoResult, Protocol, RemoteEntry};
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use tokio::fs as tfs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use chrono::{DateTime, Utc, SecondsFormat};

#[derive(Clone, Debug)]
pub struct Local {
    root: PathBuf,
    tmp_suffix: String,
}

impl Local {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
            tmp_suffix: ".nodus.tmp".into(),
        }
    }
    fn abspath(&self, remote_path: &str) -> PathBuf {
        let p = if remote_path.is_empty() { PathBuf::new() } else { PathBuf::from(remote_path) };
        self.root.join(p)
    }
}

#[async_trait]
impl Protocol for Local {
    async fn mkdirs(&mut self, remote_dir: &str) -> ProtoResult<()> {
        let d = self.abspath(remote_dir);
        tfs::create_dir_all(&d).await?;
        Ok(())
    }

    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let dir = self.abspath(remote_dir);
        let mut out = Vec::new();
        let mut rd = tfs::read_dir(&dir).await?;
        while let Some(ent) = rd.next_entry().await? {
            let md = ent.metadata().await?;
            out.push(RemoteEntry {
                path: join_remote(remote_dir, &ent.file_name().to_string_lossy()),
                size: if md.is_file() { Some(md.len()) } else { None },
                is_dir: md.is_dir(),
                modified: md.modified().ok().map(|st| {
                    let dt: DateTime<Utc> = st.into();
                    dt.to_rfc3339_opts(SecondsFormat::Millis, true)
                }),
            });
        }
        Ok(out)
    }

    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        Ok(self.abspath(remote_path).exists())
    }

    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let p = self.abspath(remote_path);
        if p.is_dir() {
            tfs::remove_dir_all(&p).await?;
        } else {
            let _ = tfs::remove_file(&p).await;
        }
        Ok(())
    }

    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        
        let (dir, _file) = split_dir_file(remote_path);
        if !dir.is_empty() {
            self.mkdirs(&dir).await?;
        }
        let dst = self.abspath(remote_path);
        let tmp = dst.with_extension(format!("{}{}", dst.extension().and_then(|s| s.to_str()).unwrap_or(""), &self.tmp_suffix));
        let tmp = if tmp == dst { dst.with_extension("nodus.tmp") } else { tmp };

        
        let mut r = tfs::File::open(local_src).await?;
        let mut w = tfs::File::create(&tmp).await?;
        let mut buf = vec![0u8; 1024 * 256];
        loop {
            let n = r.read(&mut buf).await?;
            if n == 0 { break; }
            w.write_all(&buf[..n]).await?;
        }
        w.flush().await?;
        drop(w);

        
        if let Some(parent) = dst.parent() { tfs::create_dir_all(parent).await.ok(); }
        tfs::rename(&tmp, &dst).await?;
        Ok(())
    }

    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() { tfs::create_dir_all(parent).await.ok(); }
        let src = self.abspath(remote_path);
        let mut r = tfs::File::open(&src).await?;
        let mut w = tfs::File::create(local_dst).await?;
        let mut buf = vec![0u8; 1024 * 256];
        loop {
            let n = r.read(&mut buf).await?;
            if n == 0 { break; }
            w.write_all(&buf[..n]).await?;
        }
        w.flush().await?;
        Ok(())
    }
}

