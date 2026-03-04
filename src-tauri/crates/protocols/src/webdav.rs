#![cfg(feature = "webdav")]
use super::{ProtoError, ProtoResult, Protocol, RemoteEntry};
use async_trait::async_trait;
use reqwest::Client;
use std::path::Path;


#[derive(Clone)]
pub struct WebDav {
    base: String,
    client: Client,
    auth: Option<(String, String)>, 
}

impl WebDav {
    pub fn new(base: &str, auth: Option<(String,String)>) -> Self {
        Self { base: base.trim_end_matches('/').to_string(), client: Client::new(), auth }
    }
    fn url(&self, p: &str) -> String {
        format!("{}/{}", self.base, p.trim_start_matches('/'))
    }
}

#[async_trait]
impl Protocol for WebDav {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> {
        
        Ok(())
    }
    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let url = self.url(remote_dir);
        let req = self.client
            .request(reqwest::Method::from_bytes(b"PROPFIND").unwrap(), url)
            .header("Depth", "1");
        let req = if let Some((u,p)) = &self.auth { req.basic_auth(u, Some(p)) } else { req };
        let res = req.send().await?;
        if !res.status().is_success() {
            return Err(ProtoError::Other(format!("PROPFIND: HTTP {}", res.status())));
        }
        
        Ok(vec![])
    }
    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let req = self.client.head(self.url(remote_path));
        let req = if let Some((u,p)) = &self.auth { req.basic_auth(u, Some(p)) } else { req };
        let res = req.send().await?;
        Ok(res.status().is_success())
    }
    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let req = self.client.delete(self.url(remote_path));
        let req = if let Some((u,p)) = &self.auth { req.basic_auth(u, Some(p)) } else { req };
        let _ = req.send().await?;
        Ok(())
    }
    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let data = tokio::fs::read(local_src).await?;
        let req = self.client.put(self.url(remote_path));
        let req = if let Some((u,p)) = &self.auth { req.basic_auth(u, Some(p)) } else { req };
        let _ = req.body(data).send().await?;
        Ok(())
    }
    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() { tokio::fs::create_dir_all(parent).await.ok(); }
        let req = self.client.get(self.url(remote_path));
        let req = if let Some((u,p)) = &self.auth { req.basic_auth(u, Some(p)) } else { req };
        let bytes = req.send().await?.bytes().await?;
        tokio::fs::write(local_dst, bytes).await?;
        Ok(())
    }
}

