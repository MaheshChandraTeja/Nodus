use std::sync::{Arc, Mutex};
use suppaftp::FtpStream as ImplFtpStream;

use crate::{ProtoError, ProtoResult};

pub async fn upload(
    inner: Arc<Mutex<ImplFtpStream>>,
    remote_path: &str,
    data: &[u8],
) -> ProtoResult<()> {
    tokio::task::spawn_blocking({
        let inner = inner.clone();
        let remote = remote_path.to_string();
        let mut cursor = std::io::Cursor::new(data.to_vec());
        move || -> Result<(), ProtoError> {
            let mut ftp = inner.lock().unwrap();
            ftp.put_file(&remote, &mut cursor)?;
            Ok(())
        }
    }).await??;

    Ok(())
}
