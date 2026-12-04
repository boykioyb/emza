use std::io::{self, Read, Write};
use std::num::NonZeroU16;
use std::path::Path;
use std::time::{Duration, Instant};

use emza_p09_pty::{ErrorCode, Fixture, INPUT_LIMIT, Response};
use nix::errno::Errno;
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use portable_pty::{Child, CommandBuilder, ExitStatus, MasterPty, PtySize};

const DEFAULT_SIZE: Size = Size {
    rows: NonZeroU16::new(24).expect("24 is nonzero"),
    cols: NonZeroU16::new(80).expect("80 is nonzero"),
};

pub struct Size {
    rows: NonZeroU16,
    cols: NonZeroU16,
}

impl Size {
    pub fn new(rows: u16, cols: u16) -> Result<Self, ErrorCode> {
        if rows > 60 || cols > 160 {
            return Err(ErrorCode::InvalidSize);
        }
        Ok(Self {
            rows: NonZeroU16::new(rows).ok_or(ErrorCode::InvalidSize)?,
            cols: NonZeroU16::new(cols).ok_or(ErrorCode::InvalidSize)?,
        })
    }

    fn pty(&self) -> PtySize {
        PtySize {
            rows: self.rows.get(),
            cols: self.cols.get(),
            pixel_width: 0,
            pixel_height: 0,
        }
    }
}

pub struct Terminal {
    master: Box<dyn MasterPty + Send>,
    reader: Box<dyn Read + Send>,
    writer: Box<dyn Write + Send>,
    pub child: Box<dyn Child + Send + Sync>,
    parser: vt100::Parser,
    eof: bool,
    read_failed: bool,
    exit: Option<ExitStatus>,
}

impl Terminal {
    pub fn spawn(fixture: Fixture, dir: &Path) -> io::Result<Self> {
        let (program, args): (&str, &[&str]) = match fixture {
            Fixture::Vim => (
                "/usr/bin/vim",
                &[
                    "-N",
                    "-u",
                    "NONE",
                    "-i",
                    "NONE",
                    "-n",
                    "-M",
                    "-Z",
                    "-c",
                    "set laststatus=2",
                    "vim.txt",
                ],
            ),
            Fixture::Less => ("/usr/bin/less", &["-N", "--", "less.txt"]),
            Fixture::Probe => ("/bin/sh", &["-c", include_str!("probe.sh")]),
            Fixture::Interrupt => ("/bin/sh", &["-c", include_str!("interrupt.sh")]),
        };
        let mut cmd = CommandBuilder::new(program);
        cmd.args(args);
        cmd.cwd(dir);
        cmd.env_clear();
        cmd.env("HOME", dir);
        cmd.env("PATH", "/usr/bin:/bin");
        cmd.env("TERM", "xterm-256color");
        cmd.env("LC_ALL", "en_US.UTF-8");
        cmd.env("LESSSECURE", "1");

        let pair = portable_pty::native_pty_system()
            .openpty(DEFAULT_SIZE.pty())
            .map_err(io::Error::other)?;
        let fd = pair.master.as_raw_fd().ok_or(io::ErrorKind::Unsupported)?;
        let flags = OFlag::from_bits_retain(fcntl(fd, FcntlArg::F_GETFL)?);
        // Reader and writer duplicate this open file description on Unix.
        fcntl(fd, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK))?;
        let reader = pair.master.try_clone_reader().map_err(io::Error::other)?;
        let writer = pair.master.take_writer().map_err(io::Error::other)?;
        let child = pair.slave.spawn_command(cmd).map_err(io::Error::other)?;
        Ok(Self {
            master: pair.master,
            reader,
            writer,
            child,
            parser: vt100::Parser::new(DEFAULT_SIZE.rows, DEFAULT_SIZE.cols, 100),
            eof: false,
            read_failed: false,
            exit: None,
        })
    }

    pub fn pump(&mut self) {
        if !self.eof && !self.read_failed {
            let mut bytes = [0; 4096];
            for _ in 0..8 {
                match self.reader.read(&mut bytes) {
                    Ok(0) => self.eof = true,
                    Ok(n) => {
                        self.parser.process(&bytes[..n]);
                        continue;
                    }
                    Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                    Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                    // Linux can return EIO when the last slave closes.
                    Err(err) if err.raw_os_error() == Some(Errno::EIO as i32) => self.eof = true,
                    Err(_) => self.read_failed = true,
                }
                break;
            }
        }
        if self.exit.is_none() {
            match self.child.try_wait() {
                Ok(Some(status)) => self.exit = Some(status),
                Ok(None) => {}
                Err(_) => self.read_failed = true,
            }
        }
    }

    pub fn snapshot(&self) -> Result<Response, ErrorCode> {
        if self.read_failed {
            return Err(ErrorCode::PtyUnavailable);
        }
        let screen = self.parser.screen();
        let (rows, cols) = screen.size();
        Ok(Response::Snapshot {
            rows: rows.get(),
            cols: cols.get(),
            ansi: screen.contents_formatted(),
            alternate: screen.alternate_screen(),
            foreground_pgid: self.master.process_group_leader(),
            exited: self.exit.is_some(),
            exit_signal: self
                .exit
                .as_ref()
                .and_then(ExitStatus::signal)
                .map(str::to_owned),
        })
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<Response, ErrorCode> {
        if self.exit.is_some() {
            return Err(ErrorCode::Exited);
        }
        if bytes.is_empty() || bytes.len() > INPUT_LIMIT {
            return Err(ErrorCode::InvalidInput);
        }
        // Report short writes. A client must send only the unaccepted suffix.
        // Ctrl+C is ordinary input: ISIG/VINTR routes it to the TTY foreground group.
        let bytes = self.writer.write(bytes).map_err(|err| {
            if err.kind() == io::ErrorKind::WouldBlock {
                ErrorCode::Backpressure
            } else {
                ErrorCode::PtyUnavailable
            }
        })?;
        Ok(Response::Written { bytes })
    }

    pub fn resize(&mut self, size: Size) -> Result<Response, ErrorCode> {
        if self.exit.is_some() {
            return Err(ErrorCode::Exited);
        }
        self.master
            .resize(size.pty())
            .map_err(|_| ErrorCode::PtyUnavailable)?;
        self.parser.set_size(size.rows, size.cols);
        Ok(Response::Ok)
    }

    /// Close the controlling terminal before falling back to SIGKILL for the
    /// owned, unreaped direct child. The caller sees a shutdown timeout.
    pub fn shutdown(self) -> io::Result<()> {
        let Self {
            mut child,
            master,
            reader,
            writer,
            ..
        } = self;
        drop((writer, reader, master));
        let started = Instant::now();
        let mut sent_kill = false;
        loop {
            if child.try_wait()?.is_some() {
                return Ok(());
            }
            let elapsed = started.elapsed();
            if elapsed >= Duration::from_millis(500) {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "PTY child did not exit",
                ));
            }
            if !sent_kill && elapsed >= Duration::from_millis(150) {
                use nix::sys::signal::{Signal, kill};
                use nix::unistd::Pid;
                let pid = child
                    .process_id()
                    .and_then(|pid| i32::try_from(pid).ok())
                    .filter(|&pid| pid > 0)
                    .ok_or(io::ErrorKind::InvalidData)?;
                match kill(Pid::from_raw(pid), Signal::SIGKILL) {
                    Ok(()) | Err(Errno::ESRCH) => sent_kill = true,
                    Err(err) => return Err(err.into()),
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
