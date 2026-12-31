//! Single-instance local IPC dispatcher for routing external `uc-share.com` and `ucweb://` links.

use std::path::{Path, PathBuf};

use crate::models::error::Result;

/// Returns the default per-user IPC socket path for single-instance deep-link routing.
#[must_use]
pub fn default_ipc_socket_path() -> PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR")
        && !runtime_dir.trim().is_empty()
    {
        return PathBuf::from(runtime_dir).join("santak-browser.sock");
    }
    std::env::temp_dir().join("santak-browser.sock")
}

/// Attempts to forward a deep-link URL to an already-running Santak instance.
///
/// Returns `Ok(true)` if an active instance accepted the URL, or `Ok(false)` if no
/// instance is listening.
#[cfg(unix)]
pub async fn try_forward_deep_link(socket_path: &Path, url: &str) -> Result<bool> {
    use tokio::io::AsyncWriteExt;
    use tokio::net::UnixStream;

    if !socket_path.exists() {
        return Ok(false);
    }

    match UnixStream::connect(socket_path).await {
        Ok(mut stream) => {
            stream.write_all(url.as_bytes()).await?;
            stream.write_all(b"\n").await?;
            stream.shutdown().await?;
            Ok(true)
        }
        Err(_) => Ok(false),
    }
}

/// Starts a single-instance Unix domain socket listener that forwards incoming URLs to `on_url`.
#[cfg(unix)]
pub async fn run_ipc_listener<F>(socket_path: &Path, mut on_url: F) -> Result<()>
where
    F: FnMut(String) + Send + 'static,
{
    use tokio::io::{AsyncBufReadExt, BufReader};
    use tokio::net::UnixListener;

    if socket_path.exists() {
        let _ = std::fs::remove_file(socket_path);
    }
    if let Some(parent) = socket_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    let listener = UnixListener::bind(socket_path)?;
    loop {
        let (stream, _) = listener.accept().await?;
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        if reader.read_line(&mut line).await? > 0 {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                on_url(trimmed.to_owned());
            }
        }
    }
}

/// Non-Unix fallback stub.
#[cfg(not(unix))]
pub async fn try_forward_deep_link(_socket_path: &Path, _url: &str) -> Result<bool> {
    Ok(false)
}
