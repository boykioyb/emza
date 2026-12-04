//! T05-F01: dropping the host (or failing a run on timeout) must also kill the provider's
//! descendants, not only the direct child. The provider here is a shell that leaves a `sleep`
//! grandchild behind; the grandchild still holds the provider's stdout pipe.
#![allow(clippy::expect_used)]

use emza_application::provider::{ProviderSession, SessionEvent};
use emza_plugin_host::{PluginHost, SpawnSpec};
use nix::{errno::Errno, sys::signal::kill, unistd::Pid};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const PROVIDER: &str = r#"
/bin/sleep 600 &
echo $! > "$1"
printf '%s\n' '{"sdk":1,"provider":"shell-fixture","capabilities":{"interrupt":"unknown","steer":"unknown","queue":"unknown","resume":"unknown","usage":"unknown"}}'
exec /bin/cat > /dev/null
"#;

fn pid_file(tag: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("emza-plugin-host-{tag}-{}.pid", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

fn spec(pid_file: &Path) -> SpawnSpec {
    let mut spec = SpawnSpec::new("/bin/sh");
    spec.args = vec![
        "-c".into(),
        PROVIDER.into(),
        "provider-fixture".into(),
        pid_file.into(),
    ];
    spec.idle_timeout = Duration::from_millis(300);
    spec
}

fn read_pid(path: &Path) -> Pid {
    let text = std::fs::read_to_string(path).expect("grandchild pid file");
    let raw: i32 = text.trim().parse().expect("grandchild pid");
    Pid::from_raw(raw)
}

fn alive(pid: Pid) -> bool {
    !matches!(kill(pid, None), Err(Errno::ESRCH))
}

fn wait_dead(pid: Pid) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if !alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn drop_kills_provider_descendants() {
    let file = pid_file("drop");
    let host = PluginHost::spawn(&spec(&file)).expect("spawn fixture provider");
    let grandchild = read_pid(&file);
    assert!(alive(grandchild), "fixture grandchild must be running");

    drop(host);

    assert!(wait_dead(grandchild), "grandchild survived host drop");
    let _ = std::fs::remove_file(&file);
}

#[test]
fn run_timeout_kills_provider_descendants() {
    let file = pid_file("timeout");
    let mut host = PluginHost::spawn(&spec(&file)).expect("spawn fixture provider");
    let grandchild = read_pid(&file);
    assert!(alive(grandchild), "fixture grandchild must be running");

    host.start("run-timeout", "hi").expect("start");
    // The fixture never answers: the idle deadline fails the run and releases the process.
    let event = host.next(Duration::from_secs(5));
    assert!(
        matches!(&event, Some(SessionEvent::Failed(e)) if e.code == "timeout"),
        "expected a timeout failure, got {event:?}"
    );

    assert!(wait_dead(grandchild), "grandchild survived the run timeout");
    drop(host);
    let _ = std::fs::remove_file(&file);
}
