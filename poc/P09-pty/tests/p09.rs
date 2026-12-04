#![forbid(unsafe_code)]

use std::fs;
use std::num::NonZeroU16;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use emza_p09_pty::{
    ErrorCode, Fixture, REQUEST_LIMIT, RESPONSE_LIMIT, Request, Response, read_frame, write_frame,
};
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use tokio::io::AsyncWriteExt;
use tokio::net::UnixStream;
use tokio::time::{Instant, sleep, timeout};

const WAIT: Duration = Duration::from_secs(3);
const TICK: Duration = Duration::from_millis(10);

struct Daemon {
    _dir: tempfile::TempDir,
    socket: PathBuf,
    child: Child,
}

impl Daemon {
    fn start() -> Self {
        // Keep the Unix socket path within Darwin's sockaddr_un limit.
        let dir = tempfile::Builder::new()
            .prefix("p09-")
            .tempdir_in("/tmp")
            .expect("create private fixture directory");
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let vim: String = (1..=60).map(|n| format!("vim-line-{n:02}\n")).collect();
        let less: String = (1..=60).map(|n| format!("less-line-{n:02}\n")).collect();
        fs::write(dir.path().join("vim.txt"), vim).unwrap();
        fs::write(dir.path().join("less.txt"), less).unwrap();
        let socket = dir.path().join("pty.sock");
        let child = Command::new(env!("CARGO_BIN_EXE_emza-p09-pty"))
            .env_clear()
            .env("LC_ALL", "C")
            .arg(&socket)
            .stdin(Stdio::null())
            .spawn()
            .expect("start the PTY daemon as a separate process");
        Self {
            _dir: dir,
            socket,
            child,
        }
    }

    async fn connect(&self) -> Client {
        let deadline = Instant::now() + WAIT;
        loop {
            match UnixStream::connect(&self.socket).await {
                Ok(stream) => return Client(stream),
                Err(err) if Instant::now() >= deadline => panic!("daemon unavailable: {err}"),
                Err(_) => sleep(TICK).await,
            }
        }
    }

    fn terminate(&mut self) -> std::process::ExitStatus {
        if let Some(status) = self.child.try_wait().unwrap() {
            return status;
        }
        let pid = Pid::from_raw(i32::try_from(self.child.id()).unwrap());
        kill(pid, Signal::SIGTERM).expect("signal own daemon");
        let deadline = std::time::Instant::now() + WAIT;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            if std::time::Instant::now() >= deadline {
                self.child
                    .kill()
                    .expect("stop daemon after shutdown timeout");
                let status = self.child.wait().expect("reap killed daemon");
                return status;
            }
            std::thread::sleep(TICK);
        }
    }

    fn finish(mut self) {
        assert!(self.terminate().success());
        assert!(!self.socket.exists(), "clean shutdown unlinks socket");
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        // Also stop the daemon after a failing assertion.
        self.terminate();
    }
}

struct Client(UnixStream);

struct View {
    parser: vt100::Parser,
    alternate: bool,
    foreground_pgid: Option<i32>,
    exited: bool,
    exit_signal: Option<String>,
}

impl Client {
    async fn call(&mut self, request: Request) -> Response {
        timeout(WAIT, async {
            write_frame(&mut self.0, &request, REQUEST_LIMIT)
                .await
                .unwrap();
            read_frame(&mut self.0, RESPONSE_LIMIT).await.unwrap()
        })
        .await
        .expect("complete IPC exchange before deadline")
    }

    async fn open(&mut self, fixture: Fixture) -> (u64, u32) {
        let response = self.call(Request::Open { fixture }).await;
        let Response::Opened { tab, pid } = response else {
            panic!("open failed: {response:?}");
        };
        (tab, pid)
    }

    async fn acquire(&mut self, tab: u64) -> u64 {
        let response = self.call(Request::Acquire { tab }).await;
        let Response::Acquired { lease } = response else {
            panic!("acquire failed: {response:?}");
        };
        lease
    }

    async fn input(&mut self, tab: u64, lease: u64, bytes: &[u8]) {
        let response = self.call(input(tab, lease, bytes)).await;
        assert!(
            matches!(response, Response::Written { bytes: n } if n == bytes.len()),
            "{response:?}"
        );
    }

    async fn snapshot(&mut self, tab: u64) -> View {
        let response = self.call(Request::Snapshot { tab }).await;
        let Response::Snapshot {
            rows,
            cols,
            ansi,
            alternate,
            foreground_pgid,
            exited,
            exit_signal,
        } = response
        else {
            panic!("snapshot failed: {response:?}");
        };
        let mut parser = vt100::Parser::new(
            NonZeroU16::new(rows).unwrap(),
            NonZeroU16::new(cols).unwrap(),
            0,
        );
        parser.process(ansi.as_bytes());
        View {
            parser,
            alternate,
            foreground_pgid,
            exited,
            exit_signal,
        }
    }

    async fn expect_view(&mut self, tab: u64, predicate: impl Fn(&View) -> bool) -> View {
        let deadline = Instant::now() + WAIT;
        loop {
            let view = self.snapshot(tab).await;
            if predicate(&view) {
                return view;
            }
            assert!(
                Instant::now() < deadline,
                "unexpected screen: {:?}",
                view.parser.screen().contents()
            );
            sleep(TICK).await;
        }
    }

    async fn expect_text(&mut self, tab: u64, text: &str) -> View {
        self.expect_view(tab, |view| view.parser.screen().contents().contains(text))
            .await
    }
}

fn input(tab: u64, lease: u64, bytes: &[u8]) -> Request {
    Request::Input {
        tab,
        lease,
        bytes: bytes.to_vec(),
    }
}

fn expect_error(response: Response, expected: ErrorCode) -> String {
    let Response::Error { code, message } = response else {
        panic!("expected {expected:?}, received {response:?}");
    };
    assert_eq!(code, expected);
    assert!(!message.is_empty());
    message
}

fn row(view: &View, index: usize) -> String {
    view.parser
        .screen()
        .rows(0, view.parser.screen().size().1.get())
        .nth(index)
        .unwrap()
}

#[tokio::test]
async fn vim_and_less_tabs_render_and_scroll_independently() {
    let daemon = Daemon::start();
    let mut ui = daemon.connect().await;
    let (vim, _) = ui.open(Fixture::Vim).await;
    let (less, _) = ui.open(Fixture::Less).await;
    let vim_lease = ui.acquire(vim).await;
    let less_lease = ui.acquire(less).await;
    let initial_vim = ui
        .expect_view(vim, |view| row(view, 22).contains("vim.txt"))
        .await;
    let initial_less = ui
        .expect_view(less, |view| row(view, 23).contains("less.txt"))
        .await;
    assert!(initial_vim.alternate && initial_less.alternate);
    assert_eq!(row(&initial_vim, 0), "vim-line-01");
    assert!(row(&initial_less, 0).contains("less-line-01"));
    assert!(row(&initial_less, 22).contains("less-line-23"));

    ui.input(less, less_lease, b"G").await;
    let scrolled_less = ui
        .expect_view(less, |view| row(view, 23).starts_with("(END)"))
        .await;
    assert!(row(&scrolled_less, 22).contains("less-line-60"));
    assert_eq!(row(&ui.snapshot(vim).await, 0), "vim-line-01");

    assert!(matches!(
        ui.call(Request::Resize {
            tab: vim,
            lease: vim_lease,
            rows: 12,
            cols: 42
        })
        .await,
        Response::Ok
    ));
    let resized_vim = ui
        .expect_view(vim, |view| {
            view.parser.screen().size().0.get() == 12 && row(view, 10).contains("vim.txt")
        })
        .await;
    assert_eq!(resized_vim.parser.screen().size().1.get(), 42);
    assert_eq!(row(&resized_vim, 0), "vim-line-01");
    assert!(row(&ui.snapshot(less).await, 22).contains("less-line-60"));

    ui.input(vim, vim_lease, b"G").await;
    ui.expect_view(vim, |view| row(view, 9) == "vim-line-60")
        .await;
    ui.input(vim, vim_lease, b":q\r").await;
    ui.input(less, less_lease, b"q").await;
    ui.expect_view(vim, |view| view.exited && !view.alternate)
        .await;
    ui.expect_view(less, |view| view.exited && !view.alternate)
        .await;
    println!(
        "Vim and less: two alternate screens, independent scroll, status rows verified; Vim redrew at 12x42."
    );
    daemon.finish();
}

#[tokio::test]
async fn unicode_cells_preserve_combining_marks_and_wide_glyphs() {
    let daemon = Daemon::start();
    let mut ui = daemon.connect().await;
    let (tab, _) = ui.open(Fixture::Probe).await;
    let lease = ui.acquire(tab).await;
    ui.expect_text(tab, "READY 24 80").await;
    let text = "Tiếng a\u{0302}\u{0301} 日本 😀|";
    ui.input(tab, lease, format!("{text}\r").as_bytes()).await;
    let view = ui.expect_text(tab, &format!("INPUT {text}")).await;
    let screen = view.parser.screen();
    for (col, glyph) in [
        (12, "a\u{0302}\u{0301}"),
        (14, "日"),
        (16, "本"),
        (19, "😀"),
        (21, "|"),
    ] {
        let cell = screen.cell(1, col).unwrap();
        assert_eq!(cell.contents(), glyph, "column {col}");
        if col == 14 || col == 16 || col == 19 {
            assert!(cell.is_wide());
            assert!(screen.cell(1, col + 1).unwrap().is_wide_continuation());
        }
    }
    println!(
        "Unicode: {text}; verified combining cell, double-width continuations and following separator."
    );
    daemon.finish();
}

#[tokio::test]
async fn resize_delivers_sigwinch_and_ctrl_c_interrupts_only_target_group() {
    let daemon = Daemon::start();
    let mut ui = daemon.connect().await;
    let (probe, probe_pid) = ui.open(Fixture::Probe).await;
    let (target, target_pid) = ui.open(Fixture::Interrupt).await;
    let probe_lease = ui.acquire(probe).await;
    let target_lease = ui.acquire(target).await;
    let probe_view = ui.expect_text(probe, "READY 24 80").await;
    let target_view = ui.expect_text(target, "INTERRUPT READY").await;
    assert_eq!(
        probe_view.foreground_pgid,
        Some(i32::try_from(probe_pid).unwrap())
    );
    assert_eq!(
        target_view.foreground_pgid,
        Some(i32::try_from(target_pid).unwrap())
    );
    assert_ne!(probe_view.foreground_pgid, target_view.foreground_pgid);

    expect_error(
        ui.call(Request::Resize {
            tab: probe,
            lease: probe_lease,
            rows: 0,
            cols: 97,
        })
        .await,
        ErrorCode::InvalidSize,
    );
    assert_eq!(ui.snapshot(probe).await.parser.screen().size().0.get(), 24);
    assert!(matches!(
        ui.call(Request::Resize {
            tab: probe,
            lease: probe_lease,
            rows: 36,
            cols: 97
        })
        .await,
        Response::Ok
    ));
    let resized = ui.expect_text(probe, "WINCH 36 97").await;
    assert_eq!(resized.parser.screen().size().0.get(), 36);
    assert_eq!(resized.parser.screen().size().1.get(), 97);
    let unchanged = ui.snapshot(target).await;
    assert_eq![unchanged.parser.screen().size().0.get(), 24];
    assert_eq![unchanged.parser.screen().size().1.get(), 80];

    ui.input(target, target_lease, b"\x03").await;
    let exited = ui.expect_view(target, |view| view.exited).await;
    assert!(
        matches!(
            exited.exit_signal.as_deref(),
            Some("Interrupt: 2" | "Interrupt")
        ),
        "expected SIGINT, got {:?}",
        exited.exit_signal
    );
    ui.input(probe, probe_lease, b"still-alive\r").await;
    let alive = ui.expect_text(probe, "INPUT still-alive").await;
    assert!(!alive.exited);
    assert!(!alive.parser.screen().contents().contains("INT probe"));
    println!(
        "SIGWINCH: stty 24x80 -> 36x97; Ctrl+C caused SIGINT in target PGID only; sibling accepted input."
    );
    daemon.finish();
}

#[tokio::test]
async fn lease_race_rejects_loser_and_revoked_tokens() {
    let daemon = Daemon::start();
    let mut first = daemon.connect().await;
    let mut second = daemon.connect().await;
    let (tab, pid) = first.open(Fixture::Probe).await;
    first.expect_text(tab, "READY 24 80").await;

    let (reply_a, reply_b) = tokio::join!(
        first.call(Request::Acquire { tab }),
        second.call(Request::Acquire { tab })
    );
    let (mut winner, mut loser, lease, denied) = match (reply_a, reply_b) {
        (Response::Acquired { lease }, denied) => (first, second, lease, denied),
        (denied, Response::Acquired { lease }) => (second, first, lease, denied),
        replies => panic!("expected exactly one lease grant: {replies:?}"),
    };
    let denial = expect_error(denied, ErrorCode::LeaseBusy);
    expect_error(
        loser.call(input(tab, lease, b"DENIED\r")).await,
        ErrorCode::LeaseRequired,
    );
    expect_error(
        loser
            .call(Request::Resize {
                tab,
                lease,
                rows: 36,
                cols: 97,
            })
            .await,
        ErrorCode::LeaseRequired,
    );
    winner.input(tab, lease, b"winner\r").await;
    loser.expect_text(tab, "INPUT winner").await;
    assert!(matches!(
        winner.call(Request::Release { tab, lease }).await,
        Response::Ok
    ));

    let replacement = winner.acquire(tab).await;
    assert_ne!(replacement, lease);
    expect_error(
        winner.call(input(tab, lease, b"REVOKED\r")).await,
        ErrorCode::LeaseRequired,
    );
    expect_error(
        winner.call(Request::Release { tab, lease }).await,
        ErrorCode::LeaseRequired,
    );
    drop(winner);

    let deadline = Instant::now() + WAIT;
    let transferred = loop {
        match loser.call(Request::Acquire { tab }).await {
            Response::Acquired { lease } => break lease,
            response => {
                expect_error(response, ErrorCode::LeaseBusy);
                assert!(
                    Instant::now() < deadline,
                    "socket disconnect did not release lease"
                );
                sleep(TICK).await;
            }
        }
    };
    assert_ne!(transferred, replacement);
    loser.input(tab, transferred, b"after-detach\r").await;
    let view = loser.expect_text(tab, "INPUT after-detach").await;
    assert_eq!(view.foreground_pgid, Some(i32::try_from(pid).unwrap()));
    let output = view.parser.screen().contents();
    assert!(!output.contains("DENIED") && !output.contains("REVOKED"));
    println!(
        "Lease contention: exactly one winner; {denial} Stale writes denied; same PTY used after detach."
    );
    daemon.finish();
}

#[tokio::test]
async fn oversized_frame_is_rejected_and_daemon_remains_available() {
    let daemon = Daemon::start();
    let mut malformed = daemon.connect().await;
    let mut observer = daemon.connect().await;
    let (tab, _) = observer.open(Fixture::Probe).await;
    malformed
        .0
        .write_u32(u32::try_from(REQUEST_LIMIT + 1).unwrap())
        .await
        .unwrap();
    let frame = timeout(
        WAIT,
        read_frame::<Response>(&mut malformed.0, RESPONSE_LIMIT),
    )
    .await
    .unwrap();
    assert_eq!(frame.unwrap_err().kind(), std::io::ErrorKind::UnexpectedEof);
    observer.expect_text(tab, "READY 24 80").await;
    daemon.finish();
}
