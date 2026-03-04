use async_trait::async_trait;
use nodus_protocols::{Protocol, ProtoError, ProtoResult, RemoteEntry};
use reqwest::Client;
use serde_json::json;
use std::path::Path;


#[derive(Clone)]
pub struct DropboxProto {
    client: Client,
    token: String,
    root: String, 
}

impl DropboxProto {
    pub fn new(token: &str, root: Option<&str>) -> Self {
        Self {
            client: Client::new(),
            token: token.to_string(),
            root: root.unwrap_or("").to_string(),
        }
    }
    fn path(&self, remote_path: &str) -> String {
        if self.root.is_empty() { format!("/{}", remote_path.trim_start_matches('/')) }
        else { format!("{}/{}", self.root.trim_end_matches('/'), remote_path.trim_start_matches('/')) }
    }
}

#[async_trait]
impl Protocol for DropboxProto {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> { Ok(()) } 
    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let url = "https://api.dropboxapi.com/2/files/list_folder";
        let body = json!({ "path": self.path(remote_dir), "recursive": false });
        let res = self.client.post(url).bearer_auth(&self.token).json(&body).send().await?;
        if !res.status().is_success() { return Err(ProtoError::Other(format!("list: {}", res.status()))); }
        let v: serde_json::Value = res.json().await?;
        let mut out = vec![];
        if let Some(entries) = v.get("entries").and_then(|e| e.as_array()) {
            for e in entries {
                let name = e.get("path_display").and_then(|x| x.as_str()).unwrap_or_default().to_string();
                let is_dir = e.get(".tag").and_then(|t| t.as_str()) == Some("folder");
                let size = e.get("size").and_then(|s| s.as_u64());
                out.push(RemoteEntry { path: name, size, is_dir, modified: None });
            }
        }
        Ok(out)
    }
    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let url = "https://api.dropboxapi.com/2/files/get_metadata";
        let body = json!({ "path": self.path(remote_path) });
        let res = self.client.post(url).bearer_auth(&self.token).json(&body).send().await?;
        Ok(res.status().is_success())
    }
    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let url = "https://api.dropboxapi.com/2/files/delete_v2";
        let body = json!({ "path": self.path(remote_path) });
        let _ = self.client.post(url).bearer_auth(&self.token).json(&body).send().await?;
        Ok(())
    }
    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let url = "https://content.dropboxapi.com/2/files/upload";
        let data = tokio::fs::read(local_src).await?;
        let arg = json!({
          "path": self.path(remote_path),
          "mode": "overwrite",
          "mute": true
        });
        let res = self.client.post(url)
          .bearer_auth(&self.token)
          .header("Dropbox-API-Arg", serde_json::to_string(&arg).unwrap())
          .header("Content-Type", "application/octet-stream")
          .body(data)
          .send().await?;
        if !res.status().is_success() {
            return Err(ProtoError::Other(format!("upload: {}", res.status())));
        }
        Ok(())
    }
    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() { tokio::fs::create_dir_all(parent).await.ok(); }
        let url = "https://content.dropboxapi.com/2/files/download";
        let arg = json!({ "path": self.path(remote_path) });
        let res = self.client.post(url)
          .bearer_auth(&self.token)
          .header("Dropbox-API-Arg", serde_json::to_string(&arg).unwrap())
          .send().await?;
        if !res.status().is_success() {
            return Err(ProtoError::Other(format!("download: {}", res.status())));
        }
        let bytes = res.bytes().await?;
        tokio::fs::write(local_dst, &bytes).await?;
        Ok(())
    }
}

