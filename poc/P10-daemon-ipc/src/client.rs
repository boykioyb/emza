use crate::frame::{FrameError, Framed};
use crate::proto::*;
use crate::tls;
use std::path::PathBuf;
use tokio::io::{AsyncRead, AsyncWrite};

pub trait Io: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}
pub type Conn = Framed<Box<dyn Io>>;

#[derive(Clone)]
pub enum Target {
    Uds(PathBuf),
    /// (addr, ca_der, optional client identity)
    Mtls {
        addr: String,
        ca: Vec<u8>,
        client: Option<(Vec<u8>, Vec<u8>)>,
    },
}

#[derive(Debug)]
pub enum ClientError {
    Frame(String),
    Io(String),
    Server(String),
    Unexpected(String),
}
impl From<FrameError> for ClientError {
    fn from(e: FrameError) -> Self {
        ClientError::Frame(format!("{e:?}"))
    }
}

pub async fn dial(t: &Target) -> Result<Conn, ClientError> {
    match t {
        Target::Uds(p) => {
            let s = tokio::net::UnixStream::connect(p)
                .await
                .map_err(|e| ClientError::Io(e.to_string()))?;
            Ok(Framed::new(Box::new(s) as Box<dyn Io>))
        }
        Target::Mtls { addr, ca, client } => {
            let s = tokio::net::TcpStream::connect(addr)
                .await
                .map_err(|e| ClientError::Io(e.to_string()))?;
            let id = client.as_ref().map(|(c, k)| tls::Ident {
                cert: c.clone(),
                key: k.clone(),
            });
            let s = tls::connector(ca, id.as_ref())
                .connect(tls::server_name(), s)
                .await
                .map_err(|e| ClientError::Io(format!("tls: {e}")))?;
            Ok(Framed::new(Box::new(s) as Box<dyn Io>))
        }
    }
}

/// dial + hello. Returns (conn, epoch, principal).
pub async fn connect(t: &Target) -> Result<(Conn, u64, String), ClientError> {
    let mut c = dial(t).await?;
    c.send(&Req::Hello { min: 1, max: 1 }).await?;
    match c.recv::<Resp>().await? {
        Resp::HelloOk {
            epoch, principal, ..
        } => Ok((c, epoch, principal)),
        Resp::Error { code } => Err(ClientError::Server(code)),
        o => Err(ClientError::Unexpected(format!("{o:?}"))),
    }
}

pub async fn rpc(c: &mut Conn, r: &Req) -> Result<Resp, ClientError> {
    c.send(r).await?;
    Ok(c.recv::<Resp>().await?)
}

/// Client-side event ledger: enforces contiguity, drops (and counts) duplicates, flags gaps.
#[derive(Default, Debug, Clone)]
pub struct Ledger {
    pub last: u64,
    pub got: Vec<u64>,
    pub duplicates_dropped: u64,
    pub gaps_detected: u64,
    pub future_cursors: u64,
    pub epoch: Option<u64>,
}
impl Ledger {
    /// Returns false if the event was a duplicate (ignored).
    pub fn accept(&mut self, c: u64) -> bool {
        if c <= self.last {
            self.duplicates_dropped += 1;
            return false;
        }
        if c != self.last + 1 {
            self.gaps_detected += 1; // never silent
        }
        self.last = c;
        self.got.push(c);
        true
    }
}

pub enum Stop {
    /// stop after N new events from this connection (simulated socket drop)
    AfterEvents(u64),
    /// stop at the job's "done" event
    JobDone,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Dropped,
    Done,
    Gap { oldest: u64, latest: u64 },
    FutureCursor { requested_after: u64, latest: u64 },
    ConnLost,
}

/// One connection attempt: connect, subscribe after ledger.last, consume until `stop`. Epoch change => error.
pub async fn stream_once(
    t: &Target,
    led: &mut Ledger,
    stop: &Stop,
    on_event: &mut dyn FnMut(&Event),
) -> Result<Outcome, ClientError> {
    let (mut c, epoch, _) = connect(t).await?;
    match led.epoch {
        Some(e) if e != epoch => return Err(ClientError::Server("epoch_changed".into())),
        _ => led.epoch = Some(epoch),
    }
    c.send(&Req::Subscribe { after: led.last }).await?;
    let mut n = 0u64;
    loop {
        match c.recv::<Resp>().await {
            Ok(Resp::Event(e)) => {
                if led.accept(e.cursor) {
                    n += 1;
                    on_event(&e);
                }
                if let Stop::JobDone = stop
                    && e.kind == "done"
                {
                    return Ok(Outcome::Done);
                }
                if let Stop::AfterEvents(k) = stop
                    && n >= *k
                {
                    return Ok(Outcome::Dropped); // conn dropped on return
                }
            }
            Ok(Resp::CaughtUp { .. }) => {}
            Ok(Resp::Gap { oldest, latest, .. }) => {
                led.gaps_detected += 1;
                return Ok(Outcome::Gap { oldest, latest });
            }
            Ok(Resp::FutureCursor {
                requested_after,
                latest,
                ..
            }) => {
                led.future_cursors += 1;
                return Ok(Outcome::FutureCursor {
                    requested_after,
                    latest,
                });
            }
            Ok(Resp::Error { code }) => return Err(ClientError::Server(code)),
            Ok(o) => return Err(ClientError::Unexpected(format!("{o:?}"))),
            Err(_) => return Ok(Outcome::ConnLost),
        }
    }
}
