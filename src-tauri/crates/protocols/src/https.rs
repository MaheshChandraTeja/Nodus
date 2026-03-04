#![cfg(feature = "https")]
use super::{ProtoError, ProtoResult, Protocol, RemoteEntry};
use async_trait::async_trait;
use reqwest::{Client, Method};
use std::path::Path;

#[derive(Clone)]
pub struct Https {
    base: String,
    client: Client,
    auth_header: Option<String>,
}

impl Https {
    pub fn new(base: &str, auth_header: Option<String>) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            client: Client::new(),
            auth_header,
        }
    }
    fn url(&self, remote_path: &str) -> String {
        format!("{}/{}", self.base, remote_path.trim_start_matches('/'))
    }
}

#[async_trait]
impl Protocol for Https {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> { Ok(()) } 
    async fn list(&mut self, _remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        Err(ProtoError::Other("HTTPS generic listing not supported".into()))
    }
    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let mut req = self.client.request(Method::HEAD, self.url(remote_path));
        if let Some(h) = &self.auth_header { req = req.header("Authorization", h); }
        let res = req.send().await?;
        Ok(res.status().is_success())
    }
    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let mut req = self.client.request(Method::DELETE, self.url(remote_path));
        if let Some(h) = &self.auth_header { req = req.header("Authorization", h); }
        let _ = req.send().await?;
        Ok(())
    }
    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let data = tokio::fs::read(local_src).await?;
        let mut req = self.client.put(self.url(remote_path));
        if let Some(h) = &self.auth_header { req = req.header("Authorization", h); }
        let _ = req.body(data).send().await?;
        Ok(())
    }
    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() { tokio::fs::create_dir_all(parent).await.ok(); }
        let mut req = self.client.get(self.url(remote_path));
        if let Some(h) = &self.auth_header { req = req.header("Authorization", h); }
        let bytes = req.send().await?.bytes().await?;
        tokio::fs::write(local_dst, bytes).await?;
        Ok(())
    }
}

