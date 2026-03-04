use async_trait::async_trait;
use nodus_protocols::{Protocol, ProtoError, ProtoResult, RemoteEntry};
use reqwest::Client;
use serde_json::json;
use std::path::Path;
use urlencoding::encode;

#[derive(Clone)]
pub struct GDriveProto {
    client: Client,
    token: String,
}

impl GDriveProto {
    pub fn new(token: &str) -> Self {
        Self { client: Client::new(), token: token.to_string() }
    }

    fn split(&self, remote_path: &str) -> (String, String) {
        
        let s = remote_path.trim_matches('/');
        match s.split_once('/') {
            Some((f, name)) => (f.to_string(), name.to_string()),
            None => ("root".to_string(), s.to_string()),
        }
    }

    fn http_err<S: Into<String>>(where_: &str, s: S) -> ProtoError {
        ProtoError::Other(format!("{where_}: {}", s.into()))
    }

    async fn find_file_id(&self, folder_id: &str, name: &str) -> ProtoResult<Option<String>> {
        
        let esc_name = name.replace('\'', "\\'");
        let q = format!("name='{}' and '{}' in parents and trashed=false", esc_name, folder_id);
        let url = format!(
            "https://www.googleapis.com/drive/v3/files?q={}&fields=files(id,name)",
            encode(&q)
        );
        let res = self.client.get(url).bearer_auth(&self.token).send().await?;
        if !res.status().is_success() {
            return Ok(None);
        }
        let v: serde_json::Value = res.json().await?;
        let id = v
            .get("files").and_then(|a| a.as_array())
            .and_then(|arr| arr.get(0))
            .and_then(|x| x.get("id")).and_then(|x| x.as_str())
            .map(|s| s.to_string());
        Ok(id)
    }
}

#[async_trait]
impl Protocol for GDriveProto {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> { Ok(()) } 

    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let folder_id = remote_dir.trim_matches('/').to_string();

        let mut page_token: Option<String> = None;
        let mut out = Vec::new();

        loop {
            let mut url = format!(
                "https://www.googleapis.com/drive/v3/files?q={} in parents and trashed=false&fields=nextPageToken,files(id,name,size,modifiedTime,mimeType)",
                encode(&format!("'{}'", folder_id))
            );
            if let Some(t) = &page_token {
                url.push_str("&pageToken=");
                url.push_str(&encode(t));
            }

            let res = self.client.get(&url).bearer_auth(&self.token).send().await?;
            if !res.status().is_success() {
                return Err(Self::http_err("list", res.status().to_string()));
            }
            let v: serde_json::Value = res.json().await?;

            if let Some(arr) = v.get("files").and_then(|a| a.as_array()) {
                for f in arr {
                    out.push(RemoteEntry {
                        path: format!("{}/{}", folder_id, f.get("name").and_then(|s| s.as_str()).unwrap_or_default()),
                        size: f.get("size").and_then(|s| s.as_str()).and_then(|s| s.parse::<u64>().ok()),
                        is_dir: f.get("mimeType").and_then(|m| m.as_str()) == Some("application/vnd.google-apps.folder"),
                        modified: f.get("modifiedTime").and_then(|t| t.as_str()).map(|s| s.to_string()),
                    });
                }
            }

            page_token = v.get("nextPageToken").and_then(|t| t.as_str()).map(|s| s.to_string());
            if page_token.is_none() { break; }
        }

        Ok(out)
    }

    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let (folder_id, name) = self.split(remote_path);
        Ok(self.find_file_id(&folder_id, &name).await?.is_some())
    }

    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let (folder_id, name) = self.split(remote_path);
        if let Some(id) = self.find_file_id(&folder_id, &name).await? {
            let url = format!("https://www.googleapis.com/drive/v3/files/{}", id);
            let res = self.client.delete(url).bearer_auth(&self.token).send().await?;
            if !res.status().is_success() {
                return Err(Self::http_err("delete", res.status().to_string()));
            }
        }
        Ok(())
    }

    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let (folder_id, name) = self.split(remote_path);
        let file_bytes = tokio::fs::read(local_src).await?;

        
        if let Some(id) = self.find_file_id(&folder_id, &name).await? {
            
            let meta = json!({ "name": name, "parents": [folder_id] });
            let url = format!("https://www.googleapis.com/upload/drive/v3/files/{}?uploadType=multipart", id);

            let boundary = "NODUSBOUNDARY";
            let mut body = Vec::<u8>::new();
            body.extend_from_slice(format!(
                "--{}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{}\r\n",
                boundary, meta
            ).as_bytes());
            body.extend_from_slice(format!(
                "--{}\r\nContent-Type: application/octet-stream\r\n\r\n",
                boundary
            ).as_bytes());
            body.extend_from_slice(&file_bytes);
            body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());

            let res = self.client
                .patch(url)
                .bearer_auth(&self.token)
                .header("Content-Type", format!("multipart/related; boundary={}", boundary))
                .body(body)
                .send().await?;

            if !res.status().is_success() {
                return Err(Self::http_err("update(upload)", res.status().to_string()));
            }
        } else {
            
            let meta = json!({ "name": name, "parents": [folder_id] });
            let url = "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart";

            let boundary = "NODUSBOUNDARY";
            let mut body = Vec::<u8>::new();
            body.extend_from_slice(format!(
                "--{}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{}\r\n",
                boundary, meta
            ).as_bytes());
            body.extend_from_slice(format!(
                "--{}\r\nContent-Type: application/octet-stream\r\n\r\n",
                boundary
            ).as_bytes());
            body.extend_from_slice(&file_bytes);
            body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());

            let res = self.client
                .post(url)
                .bearer_auth(&self.token)
                .header("Content-Type", format!("multipart/related; boundary={}", boundary))
                .body(body)
                .send().await?;

            if !res.status().is_success() {
                return Err(Self::http_err("create(upload)", res.status().to_string()));
            }
        }

        Ok(())
    }

    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() { tokio::fs::create_dir_all(parent).await.ok(); }
        let (folder_id, name) = self.split(remote_path);
        if let Some(id) = self.find_file_id(&folder_id, &name).await? {
            let url = format!("https://www.googleapis.com/drive/v3/files/{}?alt=media", id);
            let res = self.client.get(url).bearer_auth(&self.token).send().await?;
            if !res.status().is_success() {
                return Err(Self::http_err("download", res.status().to_string()));
            }
            let bytes = res.bytes().await?;
            tokio::fs::write(local_dst, &bytes).await?;
            Ok(())
        } else {
            Err(ProtoError::Other("file not found".into()))
        }
    }
}

