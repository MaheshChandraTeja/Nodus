
pub use nodus_protocols::{Protocol, ProtoError, ProtoResult, RemoteEntry};

#[cfg(feature = "s3")]      pub mod s3;
#[cfg(feature = "gcs")]     pub mod gcs;
#[cfg(feature = "dropbox")] pub mod dropbox;
#[cfg(feature = "gdrive")]  pub mod gdrive;
#[cfg(feature = "azure")] pub mod azure_blob;

pub use s3::S3Proto;
pub use gcs::GcsProto;

#[cfg(feature = "azure")]
pub use azure_blob::AzureBlobProto;
pub use dropbox::DropboxProto;
pub use gdrive::GDriveProto;

