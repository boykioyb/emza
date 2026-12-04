//! P07: handoff checkpoint cross-provider/node (POC code, not product format).
//! Manifest JSON (schema v2, v1 migrates in memory), content-addressed store,
//! restore with git verification, secret redaction. Provider is an opaque id string.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

pub const SCHEMA_VERSION: u32 = 2;
/// Never carried by a portable checkpoint; every manifest must declare them.
pub const REQUIRED_NOT_TRANSFERABLE: [&str; 3] = [
    "hidden_reasoning",
    "provider_opaque_cache",
    "native_session_state",
];
pub const MARK: &str = "<redacted>";

// ---------------------------------------------------------------- errors
#[derive(Debug)]
pub enum Error {
    /// exit 64
    Usage(String),
    /// exit 65: hash, tree, schema, secret
    Data(&'static str, String),
    /// exit 78
    Config(&'static str, String),
    /// exit 70
    Internal(String),
}
pub type Res<T> = Result<T, Error>;

impl Error {
    pub fn data(code: &'static str, msg: impl Into<String>) -> Self {
        Error::Data(code, msg.into())
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::Usage(_) => 64,
            Error::Data(..) => 65,
            Error::Config(..) => 78,
            Error::Internal(_) => 70,
        }
    }
    /// Stable machine code printed on stderr.
    pub fn code(&self) -> String {
        match self {
            Error::Usage(_) => "E_USAGE".into(),
            Error::Data(c, _) | Error::Config(c, _) => format!("E_{}", c.to_uppercase()),
            Error::Internal(_) => "E_INTERNAL".into(),
        }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Usage(m) | Error::Internal(m) => write!(f, "{}: {m}", self.code()),
            Error::Data(_, m) | Error::Config(_, m) => write!(f, "{}: {m}", self.code()),
        }
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Internal(format!("io: {e}"))
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::data("json_invalid", e.to_string())
    }
}

// ---------------------------------------------------------------- helpers
pub fn sha_hex(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}
fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Run git with an isolated environment. `input` = stdin bytes, `index` = GIT_INDEX_FILE.
/// Returns raw stdout; non-zero exit is an error.
pub fn git(dir: &Path, args: &[&str], input: Option<&[u8]>, index: Option<&Path>) -> Res<Vec<u8>> {
    let home = std::env::var_os("HOME").unwrap_or_else(|| "/nonexistent".into());
    let mut c = Command::new("/usr/bin/git");
    c.current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home)
        .env("LC_ALL", "C")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "P07 Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00+00:00")
        .env("GIT_COMMITTER_NAME", "P07 Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00+00:00")
        .env("GIT_EDITOR", "/usr/bin/false")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(i) = index {
        c.env("GIT_INDEX_FILE", i);
    }
    let mut child = c.spawn()?;
    let out = std::thread::scope(|s| {
        if let (Some(data), Some(mut stdin)) = (input, child.stdin.take()) {
            s.spawn(move || {
                let _ = stdin.write_all(data);
            });
        }
        child.wait_with_output()
    })?;
    if !out.status.success() {
        return Err(Error::Internal(format!(
            "git {} lỗi: {}",
            args.first().copied().unwrap_or(""),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}
fn gs(dir: &Path, args: &[&str], input: Option<&[u8]>, index: Option<&Path>) -> Res<String> {
    Ok(String::from_utf8_lossy(&git(dir, args, input, index)?)
        .trim()
        .to_string())
}

// ---------------------------------------------------------------- redaction
/// (prefix, must-not-follow-alphanumeric, min token length). Whole token is replaced.
const TOKEN_PREFIXES: [(&str, bool, usize); 7] = [
    ("sk-", true, 8),
    ("ghp_", true, 8),
    ("github_pat_", true, 8),
    ("xoxb-", true, 8),
    ("AKIA", true, 12),
    ("Bearer ", false, 8),
    ("P07FAKE-", true, 4), // marker used by the POC fixtures
];
const SECRET_NAMES: [&str; 6] = ["password", "passwd", "secret", "token", "api_key", "apikey"];

fn tok(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '+' | '=')
}

fn spans(s: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (p, word_start, min) in TOKEN_PREFIXES {
        for (i, _) in s.match_indices(p) {
            if word_start
                && s[..i]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_alphanumeric())
            {
                continue;
            }
            let start = i + p.len();
            let n: usize = s[start..]
                .chars()
                .take_while(|c| tok(*c))
                .map(char::len_utf8)
                .sum();
            if n >= min {
                out.push((i, start + n));
            }
        }
    }
    for (j, _) in s.match_indices('=') {
        let name: String = s[..j]
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let lname = name.to_lowercase();
        if SECRET_NAMES.iter().any(|k| lname.contains(k)) {
            let start = j + 1;
            let n: usize = s[start..]
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != '"' && *c != '\'')
                .map(char::len_utf8)
                .sum();
            if n > 0 {
                out.push((start, start + n));
            }
        }
    }
    for (i, _) in s.match_indices("-----BEGIN ") {
        if s[i..]
            .lines()
            .next()
            .is_some_and(|l| l.contains("PRIVATE KEY"))
        {
            out.push((i, s.len().min(i + 64)));
        }
    }
    out.retain(|&(a, b)| !s[a..b].starts_with(MARK));
    out.sort_unstable();
    out
}

pub fn contains_secret(s: &str) -> bool {
    !spans(s).is_empty()
}

pub fn redact(s: &str) -> String {
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (a, b) in spans(s) {
        match merged.last_mut() {
            Some(l) if a <= l.1 => l.1 = l.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    let mut out = s.to_string();
    for &(a, b) in merged.iter().rev() {
        out.replace_range(a..b, MARK);
    }
    out
}

// ---------------------------------------------------------------- manifest
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatedBy {
    pub node_id: String,
    pub provider_id: String,
    #[serde(default)]
    pub lease_epoch: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRef {
    pub id: String,
    pub version: u32,
    #[serde(default)]
    pub lineage: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceRef {
    pub base_commit: String,
    pub head_commit: String,
    pub tree_hash: String,
    pub patch_blob: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRef {
    pub path: String,
    /// blob id of the path at HEAD; empty when not tracked at HEAD
    pub revision: String,
    /// sha256 of the work tree content; empty when deleted
    pub worktree_sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestResult {
    pub command: Vec<String>,
    pub exit_code: i32,
    pub output_blob: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderCaps {
    pub provider_id: String,
    pub resume_supported: bool,
}
/// Opaque native session reference with provider/account/node affinity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeSession {
    pub provider_id: String,
    pub account_id: String,
    pub node_id: String,
    pub opaque: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub created_by: CreatedBy,
    pub task: TaskRef,
    pub objective: String,
    pub acceptance: Vec<String>,
    pub completed: Vec<String>,
    pub remaining: Vec<String>,
    pub decisions: Vec<String>,
    pub workspace: WorkspaceRef,
    pub files: Vec<FileRef>,
    pub test_result: TestResult,
    pub provider_caps: ProviderCaps,
    pub native_session: Option<NativeSession>,
    pub not_transferable: Vec<String>,
}

/// v1 (no lineage/lease/caps/native ref) -> v2 in memory. Unknown version = error (fail closed).
pub fn migrate(mut v: serde_json::Value) -> Res<Manifest> {
    match v.get("schema_version").and_then(|x| x.as_u64()) {
        Some(2) => {}
        Some(1) => {
            let provider = v["created_by"]["provider_id"]
                .as_str()
                .unwrap_or("")
                .to_string();
            v["schema_version"] = 2.into();
            v["created_by"]["lease_epoch"] = 0.into();
            v["task"]["lineage"] = serde_json::json!([]);
            v["provider_caps"] =
                serde_json::json!({"provider_id": provider, "resume_supported": false});
            v["native_session"] = serde_json::Value::Null;
            // v1 never carried a native session, so declaring it not transferred is exact.
            if let Some(a) = v["not_transferable"].as_array_mut()
                && !a.iter().any(|x| x == "native_session_state")
            {
                a.push("native_session_state".into());
            }
        }
        other => {
            return Err(Error::data(
                "schema_unsupported",
                format!("schema_version {other:?}"),
            ));
        }
    }
    let m: Manifest =
        serde_json::from_value(v).map_err(|e| Error::data("manifest_invalid", e.to_string()))?;
    validate(&m)?;
    Ok(m)
}

pub fn validate(m: &Manifest) -> Res<()> {
    for r in REQUIRED_NOT_TRANSFERABLE {
        if !m.not_transferable.iter().any(|x| x == r) {
            return Err(Error::data(
                "not_transferable_missing",
                format!("thiếu mục không chuyển được: {r}"),
            ));
        }
    }
    for h in [
        &m.workspace.base_commit,
        &m.workspace.head_commit,
        &m.workspace.tree_hash,
    ] {
        if !is_hex(h, 40) {
            return Err(Error::data(
                "manifest_invalid",
                "git object id phải là 40 hex",
            ));
        }
    }
    let blobs = m
        .workspace
        .patch_blob
        .iter()
        .chain(std::iter::once(&m.test_result.output_blob));
    for b in blobs {
        if !is_hex(b, 64) {
            return Err(Error::data("manifest_invalid", "blob id phải là 64 hex"));
        }
    }
    if m.objective.trim().is_empty() || m.task.id.is_empty() {
        return Err(Error::data("manifest_invalid", "objective/task id rỗng"));
    }
    Ok(())
}

// ---------------------------------------------------------------- store
static SEQ: AtomicU64 = AtomicU64::new(0);

pub struct Store {
    root: PathBuf,
}
impl Store {
    /// Create (if needed) and open.
    pub fn new(root: &Path) -> Res<Store> {
        for d in ["blobs", "checkpoints", "tmp"] {
            fs::create_dir_all(root.join(d))?;
        }
        Ok(Store {
            root: root.to_path_buf(),
        })
    }
    /// Open an existing store; missing = configuration error.
    pub fn open(root: &Path) -> Res<Store> {
        if !root.join("blobs").is_dir() || !root.join("checkpoints").is_dir() {
            return Err(Error::Config(
                "store_missing",
                format!("store không tồn tại: {}", root.display()),
            ));
        }
        Store::new(root)
    }
    fn tmp_path(&self) -> PathBuf {
        self.root.join("tmp").join(format!(
            "w-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ))
    }
    fn tmp_dir(&self) -> PathBuf {
        self.root.join("tmp")
    }
    /// tmp -> fsync -> 0444 -> rename -> fsync dir. Existing file must hold identical bytes.
    fn write_immutable(&self, dir: &str, name: &str, bytes: &[u8]) -> Res<()> {
        let final_path = self.root.join(dir).join(name);
        if final_path.exists() {
            if fs::read(&final_path)? != bytes {
                return Err(Error::data(
                    "immutable_conflict",
                    format!("{dir}/{name} đã có với nội dung khác"),
                ));
            }
            return Ok(());
        }
        let tmp = self.tmp_path();
        let r = (|| -> Res<()> {
            let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            fs::set_permissions(&tmp, fs::Permissions::from_mode(0o444))?;
            fs::rename(&tmp, &final_path)?;
            File::open(self.root.join(dir))?.sync_all()?;
            Ok(())
        })();
        if r.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        r
    }
    pub fn put_blob(&self, bytes: &[u8]) -> Res<String> {
        let h = sha_hex(bytes);
        self.write_immutable("blobs", &h, bytes)?;
        Ok(h)
    }
    /// Verifies the id shape (path traversal) and the content hash on every read.
    pub fn get_blob(&self, id: &str) -> Res<Vec<u8>> {
        if !is_hex(id, 64) {
            return Err(Error::data("blob_id_invalid", "id phải là 64 hex"));
        }
        let b = fs::read(self.root.join("blobs").join(id)).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Error::data("blob_missing", format!("thiếu blob {id}")),
            _ => e.into(),
        })?;
        if sha_hex(&b) != id {
            return Err(Error::data(
                "blob_hash_mismatch",
                format!("hash không khớp blob {id}"),
            ));
        }
        Ok(b)
    }
    pub fn save_checkpoint(&self, m: &Manifest) -> Res<String> {
        validate(m)?;
        let bytes = serde_json::to_vec(m)?;
        if contains_secret(&String::from_utf8_lossy(&bytes)) {
            return Err(Error::data(
                "secret_in_checkpoint",
                "manifest còn khớp mẫu secret",
            ));
        }
        let id = sha_hex(&bytes);
        self.write_immutable("checkpoints", &format!("{id}.json"), &bytes)?;
        Ok(id)
    }
    pub fn load_checkpoint(&self, id: &str) -> Res<Manifest> {
        if !is_hex(id, 64) {
            return Err(Error::data("checkpoint_id_invalid", "id phải là 64 hex"));
        }
        let bytes = fs::read(self.root.join("checkpoints").join(format!("{id}.json"))).map_err(
            |e| match e.kind() {
                std::io::ErrorKind::NotFound => {
                    Error::data("checkpoint_missing", format!("thiếu checkpoint {id}"))
                }
                _ => e.into(),
            },
        )?;
        if sha_hex(&bytes) != id {
            return Err(Error::data(
                "manifest_tampered",
                "manifest bị sửa: sha256 không khớp id",
            ));
        }
        migrate(serde_json::from_slice(&bytes)?)
    }
}

// ---------------------------------------------------------------- checkpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub task_id: String,
    pub version: u32,
    pub lineage: Vec<String>,
    pub objective: String,
    pub acceptance: Vec<String>,
    pub completed: Vec<String>,
    pub remaining: Vec<String>,
    pub decisions: Vec<String>,
    pub base_commit: String,
    pub test_command: Vec<String>,
    pub node_id: String,
    pub provider_id: String,
    pub account_id: String,
    pub resume_supported: bool,
    pub native_session_opaque: Option<String>,
    pub lease_epoch: u64,
}

struct TmpIndex(PathBuf);
impl Drop for TmpIndex {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_file(self.0.with_extension("lock"));
    }
}

pub fn make_checkpoint(repo: &Path, store: &Store, spec: &Spec) -> Res<String> {
    if !repo.is_dir() {
        return Err(Error::Config(
            "repo_missing",
            format!("repo không tồn tại: {}", repo.display()),
        ));
    }
    if spec.test_command.is_empty() {
        return Err(Error::Usage("test_command rỗng".into()));
    }
    // 1. run the test command for real; record exit code and (redacted) output
    let out = Command::new(&spec.test_command[0])
        .args(&spec.test_command[1..])
        .current_dir(repo)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    let output_blob = store.put_blob(redact(&text).as_bytes())?;
    let exit_code = out.status.code().unwrap_or(-1);

    // 2. snapshot the whole work tree (tracked + untracked, binary-safe) in a private index
    let head = gs(repo, &["rev-parse", "HEAD"], None, None)?;
    let idx = TmpIndex(store.tmp_dir().join(format!("idx-{}", std::process::id())));
    let ix = Some(idx.0.as_path());
    git(repo, &["read-tree", "HEAD"], None, ix)?;
    git(repo, &["add", "-A"], None, ix)?;
    let tree = gs(repo, &["write-tree"], None, ix)?;
    let patch = git(
        repo,
        &["diff", "--binary", "--full-index", "--cached", "HEAD"],
        None,
        ix,
    )?;
    if contains_secret(&String::from_utf8_lossy(&patch)) {
        return Err(Error::data(
            "secret_in_workspace",
            "thay đổi chưa commit chứa secret: từ chối checkpoint",
        ));
    }
    let patch_blob = if patch.is_empty() {
        None
    } else {
        Some(store.put_blob(&patch)?)
    };

    // 3. file refs: paths that differ between base and the work tree
    let names = git(
        repo,
        &[
            "diff-tree",
            "-r",
            "--name-only",
            "-z",
            &spec.base_commit,
            &tree,
        ],
        None,
        None,
    )?;
    let mut files = Vec::new();
    for p in names.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let path = String::from_utf8_lossy(p).into_owned();
        let revision =
            gs(repo, &["rev-parse", &format!("HEAD:{path}")], None, None).unwrap_or_default();
        let worktree_sha256 = fs::read(repo.join(&path))
            .map(|b| sha_hex(&b))
            .unwrap_or_default();
        files.push(FileRef {
            path,
            revision,
            worktree_sha256,
        });
    }

    let m = Manifest {
        schema_version: SCHEMA_VERSION,
        created_by: CreatedBy {
            node_id: spec.node_id.clone(),
            provider_id: spec.provider_id.clone(),
            lease_epoch: spec.lease_epoch,
        },
        task: TaskRef {
            id: spec.task_id.clone(),
            version: spec.version,
            lineage: spec.lineage.clone(),
        },
        objective: redact(&spec.objective),
        acceptance: spec.acceptance.iter().map(|s| redact(s)).collect(),
        completed: spec.completed.iter().map(|s| redact(s)).collect(),
        remaining: spec.remaining.iter().map(|s| redact(s)).collect(),
        decisions: spec.decisions.iter().map(|s| redact(s)).collect(),
        workspace: WorkspaceRef {
            base_commit: spec.base_commit.clone(),
            head_commit: head,
            tree_hash: tree,
            patch_blob,
        },
        files,
        test_result: TestResult {
            command: spec.test_command.iter().map(|s| redact(s)).collect(),
            exit_code,
            output_blob,
        },
        provider_caps: ProviderCaps {
            provider_id: spec.provider_id.clone(),
            resume_supported: spec.resume_supported,
        },
        native_session: spec.native_session_opaque.as_ref().map(|o| NativeSession {
            provider_id: spec.provider_id.clone(),
            account_id: spec.account_id.clone(),
            node_id: spec.node_id.clone(),
            opaque: o.clone(),
        }),
        not_transferable: REQUIRED_NOT_TRANSFERABLE
            .iter()
            .map(|s| s.to_string())
            .collect(),
    };
    store.save_checkpoint(&m)
}

// ---------------------------------------------------------------- restore
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub node_id: String,
    pub provider_id: String,
    pub account_id: String,
    pub resume_supported: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Native,
    Portable(String),
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub pid: u32,
    pub head: String,
    pub tree_hash: String,
    pub prompt: String,
    pub native_session_used: bool,
    pub mode: String,
}

/// Native only when provider + account + node match AND both sides declare resume.
/// Capability unknown/absent => portable.
pub fn decide(m: &Manifest, t: &Target) -> Mode {
    let Some(n) = &m.native_session else {
        return Mode::Portable("không có native session ref".into());
    };
    if n.provider_id != t.provider_id {
        return Mode::Portable("khác provider".into());
    }
    if n.account_id != t.account_id {
        return Mode::Portable("khác account".into());
    }
    if n.node_id != t.node_id {
        return Mode::Portable("khác node".into());
    }
    if !m.provider_caps.resume_supported {
        return Mode::Portable("provider không khai resume".into());
    }
    if !t.resume_supported {
        return Mode::Portable("target không hỗ trợ resume".into());
    }
    Mode::Native
}

fn prompt_of(m: &Manifest, mode: &Mode) -> String {
    let list = |v: &[String]| v.iter().map(|s| format!("- {s}\n")).collect::<String>();
    format!(
        "# Bàn giao task {} (v{})\n\n## Mục tiêu\n{}\n\n## Tiêu chí nghiệm thu\n{}\n## Đã xong\n{}\n## Còn lại\n{}\n## Quyết định\n{}\n## Code\nbase {}\nhead {}\ntree {}\n\n## Test gần nhất\nlệnh: {:?}, exit code {}\n\n## Chế độ: {}\n\n## Không chuyển được (không được giả định còn giữ)\n{}",
        m.task.id,
        m.task.version,
        m.objective,
        list(&m.acceptance),
        list(&m.completed),
        list(&m.remaining),
        list(&m.decisions),
        m.workspace.base_commit,
        m.workspace.head_commit,
        m.workspace.tree_hash,
        m.test_result.command,
        m.test_result.exit_code,
        match mode {
            Mode::Native => "native".to_string(),
            Mode::Portable(r) => format!("portable ({r})"),
        },
        list(&m.not_transferable),
    )
}

pub fn restore(
    store: &Store,
    id: &str,
    source: &Path,
    dest: &Path,
    target: &Target,
) -> Res<Report> {
    let m = store.load_checkpoint(id)?;
    let patch = match &m.workspace.patch_blob {
        Some(b) => Some(store.get_blob(b)?),
        None => None,
    };
    store.get_blob(&m.test_result.output_blob)?;
    if dest.exists() && fs::read_dir(dest)?.next().is_some() {
        return Err(Error::Config(
            "dest_not_empty",
            format!("dest không rỗng: {}", dest.display()),
        ));
    }
    let r = restore_into(&m, patch.as_deref(), source, dest);
    if r.is_err() {
        let _ = fs::remove_dir_all(dest);
    }
    let (head, tree) = r?;
    let mode = decide(&m, target);
    Ok(Report {
        pid: std::process::id(),
        head,
        tree_hash: tree,
        prompt: prompt_of(&m, &mode),
        native_session_used: mode == Mode::Native,
        mode: match &mode {
            Mode::Native => "native".into(),
            Mode::Portable(r) => format!("portable: {r}"),
        },
    })
}

fn restore_into(
    m: &Manifest,
    patch: Option<&[u8]>,
    source: &Path,
    dest: &Path,
) -> Res<(String, String)> {
    let parent = dest.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let src = source
        .to_str()
        .ok_or_else(|| Error::Usage("source không phải UTF-8".into()))?;
    let dst = dest
        .to_str()
        .ok_or_else(|| Error::Usage("dest không phải UTF-8".into()))?;
    git(
        parent,
        &["clone", "--quiet", "--no-checkout", "--", src, dst],
        None,
        None,
    )?;
    git(
        dest,
        &["checkout", "--quiet", "--detach", &m.workspace.head_commit],
        None,
        None,
    )
    .map_err(|_| {
        Error::data(
            "revision_unavailable",
            format!("nguồn không có commit {}", m.workspace.head_commit),
        )
    })?;
    let head = gs(dest, &["rev-parse", "HEAD"], None, None)?;
    if head != m.workspace.head_commit {
        return Err(Error::data(
            "head_mismatch",
            "HEAD khác head_commit trong manifest",
        ));
    }
    if let Some(p) = patch {
        git(
            dest,
            &["apply", "--binary", "--whitespace=nowarn", "-"],
            Some(p),
            None,
        )
        .map_err(|e| Error::data("patch_apply_failed", e.to_string()))?;
    }
    git(dest, &["add", "-A"], None, None)?;
    let tree = gs(dest, &["write-tree"], None, None)?;
    git(dest, &["reset", "--quiet"], None, None)?;
    if tree != m.workspace.tree_hash {
        return Err(Error::data(
            "tree_mismatch",
            format!("tree {tree} khác manifest {}", m.workspace.tree_hash),
        ));
    }
    for f in &m.files {
        let got = fs::read(dest.join(&f.path))
            .map(|b| sha_hex(&b))
            .unwrap_or_default();
        if got != f.worktree_sha256 {
            return Err(Error::data(
                "file_hash_mismatch",
                format!("sha256 file {} không khớp", f.path),
            ));
        }
    }
    Ok((head, tree))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_shapes_idempotent_and_word_boundary() {
        // Built at runtime: the source holds no key-shaped literal.
        let key = format!("sk-{}", "P07FAKE0000not0a0real0key");
        let s = format!("use {key} and API_TOKEN=abc123 ok; task-12345678 stays");
        assert!(contains_secret(&s));
        let r = redact(&s);
        assert!(
            !contains_secret(&r) && !r.contains("P07FAKE") && r.contains("task-12345678 stays")
        );
        assert_eq!(redact(&r), r);
    }

    #[test]
    fn id_shape_blocks_traversal() {
        assert!(!is_hex("../../etc/passwd", 64));
        assert!(!is_hex(&"A".repeat(64), 64));
        assert!(is_hex(&"a".repeat(64), 64));
    }
}
