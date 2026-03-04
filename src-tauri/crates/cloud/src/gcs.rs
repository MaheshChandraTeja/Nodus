#![cfg(feature = "gcs")]
use async_trait::async_trait;
use nodus_protocols::{Protocol, ProtoError, ProtoResult, RemoteEntry};
use cloud_storage::{Client};
use cloud_storage::object::ListRequest;
use std::{path::Path, sync::Arc};
use futures_util::{StreamExt, pin_mut};

#[derive(Clone)]
pub struct GcsProto {
    client: Arc<Client>,
    bucket: String,
    prefix: String,
}

impl GcsProto {
    
    pub async fn new(bucket: &str, sa_json: &str, prefix: Option<&str>) -> ProtoResult<Self> {
        
        let _creds: serde_json::Value =
            serde_json::from_str(sa_json).map_err(|e| ProtoError::Other(e.to_string()))?;
        let client = Client::new();
        Ok(Self {
            client: Arc::new(client),
            bucket: bucket.to_string(),
            prefix: prefix.unwrap_or("").trim_matches('/').to_string(),
        })
    }

    fn key(&self, remote_path: &str) -> String {
        if self.prefix.is_empty() {
            remote_path.trim_start_matches('/').to_string()
        } else {
            format!("{}/{}", self.prefix, remote_path.trim_start_matches('/'))
        }
    }
}

#[async_trait]
impl Protocol for GcsProto {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> { Ok(()) }

    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let prefix = self.key(remote_dir);
        let req = ListRequest {
            prefix: if prefix.is_empty() { None } else { Some(prefix) },
            ..Default::default()
        };

        let stream = self.client
            .object()
            .list(&self.bucket, req)
            .await
            .map_err(|e| ProtoError::Other(e.to_string()))?;

        pin_mut!(stream); 

        let mut out = Vec::new();
        while let Some(page_res) = stream.next().await {
            let page = page_res.map_err(|e| ProtoError::Other(e.to_string()))?;

            for it in page.items {
                out.push(RemoteEntry {
                    path: it.name,
                    
                    size: Some(it.size as u64),
                    is_dir: false,
                    modified: Some(it.updated.to_rfc3339()),
                });
            }
        }
        Ok(out)
    }


    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let key = self.key(remote_path);
        Ok(self.client.object().read(&self.bucket, &key).await.is_ok())
    }

    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let key = self.key(remote_path);
        self.client
            .object()
            .delete(&self.bucket, &key)
            .await
            .map_err(|e| ProtoError::Other(e.to_string()))?;
        Ok(())
    }

    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let key = self.key(remote_path);
        let bytes = tokio::fs::read(local_src).await?;
        self.client
            .object()
            .create(&self.bucket, bytes, &key, "application/octet-stream")
            .await
            .map_err(|e| ProtoError::Other(e.to_string()))?;
        Ok(())
    }

    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() {
            tokio::fs::create_dir_all(parent).await.ok();
        }
        let key = self.key(remote_path);
        let data = self.client
            .object()
            .download(&self.bucket, &key)
            .await
            .map_err(|e| ProtoError::Other(e.to_string()))?;
        tokio::fs::write(local_dst, &data).await?;
        Ok(())
    }
}

