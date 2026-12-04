use crate::proto::MAX_FRAME;
use serde::{Serialize, de::DeserializeOwned};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};

#[derive(Debug)]
pub enum FrameError {
    Eof,
    TooLarge,
    Bad(String),
    Io(std::io::Error),
}
impl From<std::io::Error> for FrameError {
    fn from(e: std::io::Error) -> Self {
        FrameError::Io(e)
    }
}

pub struct Framed<S> {
    r: BufReader<tokio::io::ReadHalf<S>>,
    w: tokio::io::WriteHalf<S>,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Framed<S> {
    pub fn new(s: S) -> Self {
        let (r, w) = tokio::io::split(s);
        Self {
            r: BufReader::new(r),
            w,
        }
    }
    pub async fn send<T: Serialize>(&mut self, v: &T) -> Result<(), FrameError> {
        let mut b = serde_json::to_vec(v).map_err(|e| FrameError::Bad(e.to_string()))?;
        b.push(b'\n');
        self.w.write_all(&b).await?;
        self.w.flush().await?;
        Ok(())
    }
    /// Reads one frame; never buffers more than MAX_FRAME+1 bytes for a single line.
    pub async fn recv<T: DeserializeOwned>(&mut self) -> Result<T, FrameError> {
        let mut buf = Vec::new();
        loop {
            let avail = self.r.fill_buf().await?;
            if avail.is_empty() {
                return Err(FrameError::Eof);
            }
            if let Some(p) = avail.iter().position(|&b| b == b'\n') {
                if buf.len() + p > MAX_FRAME {
                    return Err(FrameError::TooLarge);
                }
                buf.extend_from_slice(&avail[..p]);
                self.r.consume(p + 1);
                break;
            }
            let n = avail.len();
            if buf.len() + n > MAX_FRAME {
                return Err(FrameError::TooLarge);
            }
            buf.extend_from_slice(avail);
            self.r.consume(n);
        }
        serde_json::from_slice(&buf).map_err(|e| FrameError::Bad(e.to_string()))
    }
}
