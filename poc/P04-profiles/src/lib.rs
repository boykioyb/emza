//! M1 offline fixture launcher for a trusted, provisioned profile root.
#![cfg(target_os = "macos")]

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const SECURITY: &str = "/usr/bin/security";
const DEADLINE: Duration = Duration::from_secs(10);
const SECRET_LIMIT: usize = 256;
const OFFLINE_POLICY: &str = include_str!("offline.sb");

pub struct Profile {
    home: PathBuf,
    config: PathBuf,
    keychain: PathBuf,
    provider: String,
    model: String,
}

impl Profile {
    /// Load a trusted profile with direct, non-symlink entries.
    /// Fails on a missing entry or a malformed two-line provider/model manifest.
    pub fn load(root: &Path) -> io::Result<Self> {
        let root = root.canonicalize()?;
        let home = direct_entry(&root, "home", true)?;
        let config = direct_entry(&root, "config", true)?;
        let keychain = direct_entry(&root, "keychain.keychain-db", false)?;
        let manifest = fs::read_to_string(direct_entry(&config, "profile.conf", false)?)?;
        let mut lines = manifest.lines();
        let provider = config_value(lines.next(), "provider=")?;
        let model = config_value(lines.next(), "model=")?;
        if lines.next().is_some() {
            return Err(invalid("unexpected profile config line"));
        }
        Ok(Self {
            home,
            config,
            keychain,
            provider,
            model,
        })
    }

    /// Run the trusted CLI fixture with an empty inherited environment and an
    /// offline Seatbelt policy. The fixture secret is sent on stdin, never argv.
    /// A failed lookup or sandbox launch has no unsandboxed fallback.
    pub fn run_fixture(&self, fixture: &Path, args: &[&Path]) -> io::Result<ExitStatus> {
        let fixture = fixture.canonicalize()?;
        let cli = Path::new("/bin/bash");
        let secret = self.read_fixture_secret()?;
        let mut command = Command::new("/usr/bin/sandbox-exec");
        command
            .env_clear()
            .env("HOME", &self.home)
            .env("CONFIG_DIR", &self.config)
            .env("EMZA_PROVIDER", &self.provider)
            .env("EMZA_MODEL", &self.model)
            .current_dir(&self.home)
            .arg("-p")
            .arg(OFFLINE_POLICY);
        for (name, path) in [
            ("CLI", cli),
            ("FIXTURE", fixture.as_path()),
            ("PROFILE_HOME", self.home.as_path()),
            ("PROFILE_CONFIG", self.config.as_path()),
        ] {
            let mut binding = std::ffi::OsString::from(name);
            binding.push("=");
            binding.push(path);
            command.arg("-D").arg(binding);
        }
        let mut child = BoundedChild::spawn(
            command
                .arg(cli)
                .arg(fixture)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null()),
        )?;
        child
            .process
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("missing fixture stdin"))?
            .write_all(&secret)?;
        child.wait()
    }

    fn read_fixture_secret(&self) -> io::Result<Vec<u8>> {
        let mut child = BoundedChild::spawn(
            Command::new(SECURITY)
                .env_clear()
                .args([
                    "find-generic-password",
                    "-a",
                    "emza-poc",
                    "-s",
                    "emza-poc-service",
                    "-w",
                ])
                .arg(&self.keychain)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null()),
        )?;
        if !child.wait()?.success() {
            return Err(io::Error::other("fixture Keychain lookup failed"));
        }
        let mut secret = Vec::new();
        child
            .process
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("missing Keychain output"))?
            .take(SECRET_LIMIT as u64 + 1)
            .read_to_end(&mut secret)?;
        if secret.len() > SECRET_LIMIT
            || !secret.starts_with(b"emza-poc-fake-secret-")
            || !secret.ends_with(b"\n")
            || secret.iter().filter(|&&byte| byte == b'\n').count() != 1
        {
            return Err(invalid("invalid fixture Keychain value"));
        }
        Ok(secret)
    }
}

fn direct_entry(root: &Path, name: &str, directory: bool) -> io::Result<PathBuf> {
    let path = root.join(name);
    let kind = fs::symlink_metadata(&path)?.file_type();
    if (directory && kind.is_dir()) || (!directory && kind.is_file()) {
        return Ok(path);
    }
    Err(invalid("invalid profile entry"))
}

fn config_value(line: Option<&str>, prefix: &str) -> io::Result<String> {
    line.and_then(|line| line.strip_prefix(prefix))
        .filter(|value| {
            !value.is_empty()
                && value
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-._/".contains(&byte))
        })
        .map(str::to_owned)
        .ok_or_else(|| invalid("invalid provider or model"))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

struct BoundedChild {
    process: Child,
    deadline: Instant,
}

impl BoundedChild {
    fn spawn(command: &mut Command) -> io::Result<Self> {
        Ok(Self {
            process: command.spawn()?,
            deadline: Instant::now() + DEADLINE,
        })
    }

    fn wait(&mut self) -> io::Result<ExitStatus> {
        loop {
            if let Some(status) = self.process.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= self.deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "fixture process timed out",
                ));
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for BoundedChild {
    fn drop(&mut self) {
        if matches!(self.process.try_wait(), Ok(Some(_))) {
            return;
        }
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
