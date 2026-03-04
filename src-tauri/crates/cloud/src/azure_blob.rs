#![cfg(feature = "azure")]
use async_trait::async_trait;
use futures::StreamExt;

use azure_core::new_http_client;
use azure_storage::clients::StorageAccountClient;
use azure_storage_blobs::prelude::*;

use nodus_protocols::{Protocol, ProtoError, ProtoResult, RemoteEntry};
use std::path::Path;

#[derive(Clone)]
pub struct AzureBlobProto {
    container: String,
    prefix: String,
    client: ContainerClient,
}

impl AzureBlobProto {
    pub fn new_with_sas(
        account: &str,
        container: &str,
        sas_token: &str,
        prefix: Option<&str>,
    ) -> ProtoResult<Self> {
        let http = new_http_client();

        
        let storage = StorageAccountClient::new_sas_token(http.clone(), account, sas_token);

        
        let client = storage.as_storage_client().as_container_client(container);

        Ok(Self {
            container: container.to_string(),
            prefix: prefix.unwrap_or("").trim_matches('/').to_string(),
            client,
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
impl Protocol for AzureBlobProto {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> { Ok(()) }
    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let prefix = self.key(remote_dir);
        let mut out = vec![];
        let mut stream = self.client.list_blobs().prefix(prefix).into_stream();
        while let Some(Ok(page)) = stream.next().await {
            if let Some(blobs) = page.blobs.blobs() {
                for b in blobs {
                    out.push(RemoteEntry {
                        path: b.name.clone(),
                        size: b.properties.content_length.map(|v| v as u64),
                        is_dir: false,
                        modified: b.properties.last_modified.as_ref().map(|t| t.to_rfc2822()),
                    });
                }
            }
        }
        Ok(out)
    }
    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let key = self.key(remote_path);
        let res = self.client.as_blob_client(key).get_properties().into_future().await;
        Ok(res.is_ok())
    }
    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let key = self.key(remote_path);
        let _ = self.client.as_blob_client(key).delete().into_future().await;
        Ok(())
    }
    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let key = self.key(remote_path);
        let data = tokio::fs::read(local_src).await?;
        self.client.as_blob_client(key).put_block_blob(data).into_future().await
            .map_err(|e| ProtoError::Other(e.to_string()))?;
        Ok(())
    }
    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() { tokio::fs::create_dir_all(parent).await.ok(); }
        let key = self.key(remote_path);
        let mut stream = self.client.as_blob_client(key).get().into_stream();
        let first = stream.next().await.ok_or_else(|| ProtoError::Other("no response".into()))?
            .map_err(|e| ProtoError::Other(e.to_string()))?;
        tokio::fs::write(local_dst, &first.data).await?;
        Ok(())
    }
}

