//! Discord's local format: an operation, a length and JSON, all little-endian.
use serde_json::Value;
use std::io::{Error, ErrorKind};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const LARGEST: u32 = 4 * 1024 * 1024;

pub(crate) const HANDSHAKE: u32 = 0;
pub(crate) const FRAME: u32 = 1;
pub(crate) const CLOSE: u32 = 2;
pub(crate) const PING: u32 = 3;
pub(crate) const PONG: u32 = 4;

pub(crate) async fn write(stream: &mut (impl AsyncWrite + Unpin), operation: u32, body: &Value) -> Result<(), Error> {
    let body = body.to_string();
    let length = u32::try_from(body.len()).map_err(|_| Error::from(ErrorKind::InvalidInput))?;
    let mut bytes = Vec::with_capacity(body.len() + 8);
    bytes.extend(operation.to_le_bytes());
    bytes.extend(length.to_le_bytes());
    bytes.extend(body.as_bytes());
    // One write, because Discord on Windows reads each one as a message.
    stream.write_all(&bytes).await?;
    stream.flush().await
}

pub(crate) async fn read(stream: &mut (impl AsyncRead + Unpin)) -> Result<(u32, Value), Error> {
    let operation = stream.read_u32_le().await?;
    let length = stream.read_u32_le().await?;
    if length > LARGEST {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut body = vec![0; length as usize];
    stream.read_exact(&mut body).await?;
    Ok((operation, serde_json::from_slice(&body)?))
}
