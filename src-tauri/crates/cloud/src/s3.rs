#![cfg(feature = "s3")]
use async_trait::async_trait;
use nodus_protocols::{Protocol, ProtoError, ProtoResult, RemoteEntry};
use aws_sdk_s3::{Client};
use aws_sdk_s3::config::{Builder as CfgBuilder, Credentials, Region, SharedCredentialsProvider};
use tokio::io::AsyncWriteExt;
use std::{io::{Error as IoError, ErrorKind}, path::Path};
use aws_smithy_types::byte_stream::ByteStream;
use aws_smithy_types::date_time::Format as DtFmt;

#[derive(Clone)]
pub struct S3Proto {
    client: aws_sdk_s3::Client,
    bucket: String,
    prefix: String,
    _use_path_style: bool,
}

pub struct S3Config<'a> {
    pub bucket: &'a str,
    pub region: &'a str,
    pub access_key: &'a str,
    pub secret_key: &'a str,
    pub endpoint: Option<&'a str>,     
    pub prefix: Option<&'a str>,
    pub path_style: bool,
}

impl S3Proto {
    pub async fn new(cfg: S3Config<'_>) -> ProtoResult<Self> {
        let mut b = CfgBuilder::new()
            .region(Region::new(cfg.region.to_string()))
            .credentials_provider(SharedCredentialsProvider::new(Credentials::new(
            cfg.access_key,cfg.secret_key,None,
            None,"static",)));

        if let Some(ep) = cfg.endpoint {
            b = b.endpoint_url(ep);
        }
        if cfg.path_style {
            
            b = b.force_path_style(true);
        }

        let client = Client::from_conf(b.build());
        Ok(Self {
            client,
            bucket: cfg.bucket.to_string(),
            prefix: cfg.prefix.unwrap_or("").trim_matches('/').to_string(),
            _use_path_style: cfg.path_style,
        })
    }

    fn key(&self, remote_path: &str) -> String {
        if self.prefix.is_empty() {
            remote_path.trim_start_matches('/').to_string()
        } else {
            format!("{}/{}", self.prefix, remote_path.trim_start_matches('/'))
        }
    }

    #[inline]
    fn other_io<T: std::fmt::Display>(label: &str, e: T) -> ProtoError {
        IoError::new(ErrorKind::Other, format!("{label}: {e}")).into()
    }
}

#[async_trait]
impl Protocol for S3Proto {
    async fn mkdirs(&mut self, _remote_dir: &str) -> ProtoResult<()> { Ok(()) } 

    async fn list(&mut self, remote_dir: &str) -> ProtoResult<Vec<RemoteEntry>> {
        let prefix = self.key(remote_dir);

        let mut req = self.client
            .list_objects_v2()
            .bucket(&self.bucket);

        if !prefix.is_empty() {
            
            req = req.prefix(prefix.clone());
        }

        let out = req.send().await
            .map_err(|e| Self::other_io("S3 list_objects_v2", e))?;

        let mut res = vec![];
        if let Some(objs) = out.contents {
            for o in objs {
                if let Some(k) = o.key() {
                    let modified = o
                        .last_modified()
                        .and_then(|t| t.fmt(DtFmt::DateTime)
                        .ok());

                    res.push(RemoteEntry {
                        path: k.to_string(),
                        size: o.size().map(|v| v as u64),
                        is_dir: false,
                        modified,
                    });
                }
            }
        }
        Ok(res)
    }

    async fn exists(&mut self, remote_path: &str) -> ProtoResult<bool> {
        let key = self.key(remote_path);
        let res = self.client.head_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await;
        Ok(res.is_ok())
    }

    async fn delete(&mut self, remote_path: &str) -> ProtoResult<()> {
        let key = self.key(remote_path);
        self.client.delete_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|e| Self::other_io("S3 delete_object", e))?;
        Ok(())
    }

    async fn put(&mut self, local_src: &Path, remote_path: &str) -> ProtoResult<()> {
        let key = self.key(remote_path);
        let data = tokio::fs::read(local_src).await?;
        self.client.put_object()
            .bucket(&self.bucket)
            .key(key)
            .body(ByteStream::from(data))
            .send()
            .await
            .map_err(|e| Self::other_io("S3 put_object", e))?;
        Ok(())
    }

    async fn get(&mut self, remote_path: &str, local_dst: &Path) -> ProtoResult<()> {
        if let Some(parent) = local_dst.parent() {
            tokio::fs::create_dir_all(parent).await.ok();
        }
        let key = self.key(remote_path);
        let out = self.client.get_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|e| Self::other_io("S3 get_object", e))?;

        
        let agg = out.body
            .collect()
            .await
            .map_err(|e| Self::other_io("S3 get_object body.collect", e))?;
        let bytes = agg.into_bytes();

        let mut f = tokio::fs::File::create(local_dst).await?;
        f.write_all(&bytes).await?;
        f.flush().await?;
        Ok(())
    }
}

