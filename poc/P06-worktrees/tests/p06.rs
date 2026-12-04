#![forbid(unsafe_code)]

use std::fs::{self, File};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(5);
const MAX_OUTPUT: u64 = 64 * 1024;
const EDIT: &str = include_str!("fixtures/edit.sh");
const CHECK: &str = include_str!("fixtures/check.sh");

/// Owns only children spawned by this harness, including on assertion failure.
struct Process(Child);

impl Process {
    fn wait(&mut self, label: &str) -> ExitStatus {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.0.try_wait().expect("poll owned child") {
                return status;
            }
            assert!(Instant::now() < deadline, "{label} exceeded {WAIT:?}");
            thread::sleep(POLL_INTERVAL);
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[derive(Debug)]
struct Output {
    status: ExitStatus,
    stdout: String,
    stderr: String,
}

impl Output {
    fn ok(self) -> String {
        assert!(self.status.success(), "fixture command failed: {self:?}");
        self.stdout
    }
}

struct Repo {
    dir: tempfile::TempDir,
    root: PathBuf,
    main: PathBuf,
    alpha: PathBuf,
    beta: PathBuf,
    integration: PathBuf,
    base: String,
}

impl Repo {
    fn create() -> Self {
        Self::create_with_prefix("emza-p06-")
    }

    fn create_with_prefix(prefix: &str) -> Self {
        // This is the only repository the POC initializes or modifies.
        let dir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in("/tmp")
            .expect("create private fixture root");
        let root = dir.path().canonicalize().unwrap();
        let main = root.join("main");
        fs::create_dir(&main).unwrap();
        let mut repo = Self {
            dir,
            alpha: root.join("alpha"),
            beta: root.join("beta"),
            integration: root.join("integration"),
            root,
            main,
            base: String::new(),
        };
        repo.git(&repo.main, ["init", "--initial-branch=main", "--template="])
            .ok();
        for (name, contents) in [
            ("alpha.txt", "1\n"),
            ("beta.txt", "1\n"),
            ("budget.txt", "5\n"),
            ("check.sh", CHECK),
        ] {
            fs::write(repo.main.join(name), contents).unwrap();
        }
        repo.git(
            &repo.main,
            [
                "add",
                "--",
                "alpha.txt",
                "beta.txt",
                "budget.txt",
                "check.sh",
            ],
        )
        .ok();
        repo.git(&repo.main, ["commit", "-m", "fixture base"]).ok();
        repo.base = repo.head(&repo.main);

        for (branch, path) in [
            ("worker-alpha", &repo.alpha),
            ("worker-beta", &repo.beta),
            ("integration", &repo.integration),
        ] {
            repo.git(
                &repo.main,
                [
                    "worktree",
                    "add",
                    "-b",
                    branch,
                    path.to_str().unwrap(),
                    &repo.base,
                ],
            )
            .ok();
            assert_eq!(repo.head(path), repo.base);
        }
        assert_eq!(repo.git(&repo.main, ["remote"]).ok(), "");
        repo
    }

    fn command(&self, program: &str, cwd: &Path) -> Command {
        assert!(
            [&self.main, &self.alpha, &self.beta, &self.integration]
                .map(PathBuf::as_path)
                .contains(&cwd)
        );
        let mut cmd = Command::new(program);
        cmd.current_dir(cwd)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &self.root)
            .env("TMPDIR", &self.root)
            .env("LC_ALL", "C")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_AUTHOR_NAME", "P06 Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00+00:00")
            .env("GIT_COMMITTER_NAME", "P06 Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00+00:00")
            .env("GIT_EDITOR", "/usr/bin/false")
            .stdin(Stdio::null());
        cmd
    }

    fn run(&self, mut cmd: Command, label: &str) -> Output {
        let mut stdout = tempfile::tempfile_in(&self.root).unwrap();
        let mut stderr = tempfile::tempfile_in(&self.root).unwrap();
        // File output keeps the owned child from blocking on a full pipe while waiting.
        cmd.stdout(stdout.try_clone().unwrap())
            .stderr(stderr.try_clone().unwrap());
        let mut process = Process(cmd.spawn().unwrap_or_else(|err| panic!("{label}: {err}")));
        let status = process.wait(label);
        Output {
            status,
            stdout: capture(&mut stdout),
            stderr: capture(&mut stderr),
        }
    }

    fn git<const N: usize>(&self, path: &Path, args: [&str; N]) -> Output {
        let mut cmd = self.command("/usr/bin/git", path);
        cmd.args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgSign=false",
        ])
        .args(args);
        self.run(cmd, &format!("git {}", args.join(" ")))
    }

    fn head(&self, path: &Path) -> String {
        self.git(path, ["rev-parse", "HEAD"]).ok().trim().to_owned()
    }

    fn workers(&self, edits: [(&str, &str); 2], check_dirty_removal: bool) -> [String; 2] {
        let mut workers = [
            self.spawn_worker(&self.alpha, edits[0], "alpha.ready"),
            self.spawn_worker(&self.beta, edits[1], "beta.ready"),
        ];
        let deadline = Instant::now() + WAIT;
        loop {
            assert!(
                workers
                    .iter_mut()
                    .all(|worker| worker.0.try_wait().unwrap().is_none())
            );
            if ["alpha.ready", "beta.ready"].iter().all(|name| {
                fs::read_to_string(self.root.join(name)).is_ok_and(|value| value == "ready\n")
            }) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "both workers must reach the barrier"
            );
            thread::sleep(POLL_INTERVAL);
        }
        assert_ne!(workers[0].0.id(), workers[1].0.id());

        for (path, (name, value)) in [&self.alpha, &self.beta].into_iter().zip(edits) {
            assert_eq!(read(path, name), format!("{value}\n"));
            assert_eq!(
                self.git(path, ["status", "--porcelain"]).ok(),
                format!(" M {name}\n")
            );
            assert_eq!(self.head(path), self.base);
        }
        self.assert_main_unchanged();
        println!("worker barrier: 2 real processes alive, 2 dirty worktrees, main clean");

        if check_dirty_removal {
            let dirty = self.git(
                &self.main,
                ["worktree", "remove", self.alpha.to_str().unwrap()],
            );
            assert_eq!(dirty.status.code(), Some(128), "{dirty:?}");
            assert!(dirty.stderr.contains("modified or untracked files"));
            assert_eq!(read(&self.alpha, edits[0].0), format!("{}\n", edits[0].1));
            assert_eq!(self.list_worktrees().len(), 4);
            println!(
                "git worktree remove for dirty fixture: exit 128; edit and registration preserved"
            );
        }

        for worker in &mut workers {
            worker
                .0
                .stdin
                .take()
                .unwrap()
                .write_all(b"finish\n")
                .unwrap();
        }
        for worker in &mut workers {
            assert_eq!(worker.wait("mock provider worker").code(), Some(0));
        }

        std::array::from_fn(|index| {
            let path = [&self.alpha, &self.beta][index];
            let name = edits[index].0;
            self.git(path, ["add", "--", name]).ok();
            self.git(
                path,
                [
                    "commit",
                    "-m",
                    ["worker alpha change", "worker beta change"][index],
                ],
            )
            .ok();
            let head = self.head(path);
            assert_eq!(
                self.git(path, ["diff", "--name-only", &self.base, &head])
                    .ok(),
                format!("{name}\n")
            );
            head
        })
    }

    fn spawn_worker(&self, path: &Path, edit: (&str, &str), marker: &str) -> Process {
        let mut cmd = self.command("/bin/sh", path);
        cmd.args(["-c", EDIT, "p06-mock-provider", edit.0, edit.1])
            .arg(self.root.join(marker))
            .stdin(Stdio::piped())
            .stdout(Stdio::null());
        Process(cmd.spawn().expect("launch mock provider process"))
    }

    fn assert_main_unchanged(&self) {
        assert_eq!(self.head(&self.main), self.base);
        assert_eq!(self.git(&self.main, ["status", "--porcelain"]).ok(), "");
    }

    fn merge(&self, revision: &str) -> Output {
        self.git(
            &self.integration,
            ["merge", "--no-ff", "--no-edit", revision],
        )
    }

    fn assert_unmerged(&self, paths: &str) {
        assert_eq!(
            self.git(
                &self.integration,
                ["diff", "--name-only", "--diff-filter=U", "-z"]
            )
            .ok(),
            paths
        );
    }

    fn check(&self, path: &Path) -> Output {
        let mut cmd = self.command("/bin/sh", path);
        cmd.arg("check.sh");
        self.run(cmd, "sh check.sh")
    }

    fn check_and_promote(&self) -> Output {
        let tested_head = self.head(&self.integration);
        assert_eq!(
            self.git(&self.integration, ["status", "--porcelain"]).ok(),
            ""
        );
        let result = self.check(&self.integration);
        if result.status.success() {
            assert_eq!(self.head(&self.integration), tested_head);
            assert_eq!(
                self.git(&self.integration, ["status", "--porcelain"]).ok(),
                ""
            );
            self.assert_main_unchanged();
            self.git(&self.main, ["merge", "--ff-only", &tested_head])
                .ok();
        }
        result
    }

    fn assert_promoted(&self, workers: &[String; 2]) {
        let tested_head = self.head(&self.integration);
        assert_eq!(self.head(&self.main), tested_head);
        for revision in workers {
            self.git(
                &self.main,
                ["merge-base", "--is-ancestor", revision, "HEAD"],
            )
            .ok();
        }
        assert_eq!(self.git(&self.main, ["status", "--porcelain"]).ok(), "");
    }

    /// Emza rule (P06-F02): never pass `--force`. Refuse removal while `git status --porcelain`
    /// reports anything, including untracked files; only then run a plain `worktree remove`.
    fn safe_remove(&self, path: &Path) -> bool {
        if !self.git(path, ["status", "--porcelain"]).ok().is_empty() {
            return false;
        }
        self.git(&self.main, ["worktree", "remove", path.to_str().unwrap()])
            .ok();
        true
    }

    fn list_worktrees(&self) -> Vec<PathBuf> {
        self.git(&self.main, ["worktree", "list", "--porcelain", "-z"])
            .ok()
            .split('\0')
            .filter_map(|field| field.strip_prefix("worktree "))
            .map(PathBuf::from)
            .collect()
    }

    fn cleanup(self) {
        assert_eq!(self.list_worktrees().len(), 4);
        for path in [&self.integration, &self.alpha, &self.beta] {
            self.git(&self.main, ["worktree", "remove", path.to_str().unwrap()])
                .ok();
            assert!(!path.exists());
        }
        assert_eq!(self.list_worktrees(), [self.main]);
        self.dir
            .close()
            .expect("remove the private fixture repo and directory");
        assert!(!self.root.exists());
        println!("git worktree remove (no force) exit 0 x3; list 4 -> 1; /tmp fixture removed");
    }
}

fn capture(file: &mut File) -> String {
    file.rewind().unwrap();
    let mut bytes = Vec::new();
    file.take(MAX_OUTPUT + 1).read_to_end(&mut bytes).unwrap();
    assert!(
        u64::try_from(bytes.len()).unwrap() <= MAX_OUTPUT,
        "unexpected fixture output size"
    );
    String::from_utf8(bytes).expect("fixture commands emit UTF-8")
}

fn read(path: &Path, file: &str) -> String {
    fs::read_to_string(path.join(file)).unwrap()
}

fn assert_check(check: Output, expected_exit: i32, total: u32, budget: u32) {
    assert_eq!(check.status.code(), Some(expected_exit), "{check:?}");
    assert_eq!(
        check.stdout,
        format!("fixture total={total} budget={budget}\n")
    );
    println!(
        "sh check.sh exit {expected_exit}: {}",
        check.stdout.trim_end()
    );
}

#[test]
fn disjoint_workers_merge_and_promote_after_test() {
    let repo = Repo::create();
    let workers = repo.workers([("alpha.txt", "2"), ("beta.txt", "3")], true);
    assert_eq!(read(&repo.alpha, "beta.txt"), "1\n");
    assert_eq!(read(&repo.beta, "alpha.txt"), "1\n");
    for revision in &workers {
        repo.merge(revision).ok();
        repo.assert_unmerged("");
    }
    assert_eq!(read(&repo.integration, "alpha.txt"), "2\n");
    assert_eq!(read(&repo.integration, "beta.txt"), "3\n");
    println!("disjoint merge: git merge exit 0 x2; no unmerged paths; both edits present");
    assert_check(repo.check_and_promote(), 0, 5, 5);
    repo.assert_promoted(&workers);
    repo.cleanup();
}

#[test]
fn same_line_conflict_preserves_both_worker_revisions() {
    let repo = Repo::create();
    let workers = repo.workers([("budget.txt", "6"), ("budget.txt", "7")], false);
    repo.merge(&workers[0]).ok();
    let before_conflict = repo.head(&repo.integration);
    let conflicted = repo.merge(&workers[1]);
    assert_eq!(conflicted.status.code(), Some(1), "{conflicted:?}");
    assert!(
        conflicted
            .stdout
            .contains("CONFLICT (content): Merge conflict in budget.txt")
    );
    repo.assert_unmerged("budget.txt\0");
    assert_eq!(
        repo.git(&repo.integration, ["rev-parse", "MERGE_HEAD"])
            .ok()
            .trim(),
        workers[1]
    );
    for (stage, expected) in [
        (":1:budget.txt", "5\n"),
        (":2:budget.txt", "6\n"),
        (":3:budget.txt", "7\n"),
    ] {
        assert_eq!(repo.git(&repo.integration, ["show", stage]).ok(), expected);
    }
    assert_eq!(repo.head(&repo.integration), before_conflict);
    repo.assert_main_unchanged();
    println!(
        "conflict: git merge exit 1 at budget.txt; index stages 1/2/3 = 5/6/7; main unchanged"
    );

    repo.git(&repo.integration, ["merge", "--abort"]).ok();
    assert_eq!(repo.head(&repo.integration), before_conflict);
    assert_eq!(
        repo.git(&repo.integration, ["status", "--porcelain"]).ok(),
        ""
    );
    assert_eq!(repo.head(&repo.alpha), workers[0]);
    assert_eq!(repo.head(&repo.beta), workers[1]);

    // Apply the fixture's explicit reconciliation: base 5 + worker deltas 1 + 2.
    assert_eq!(repo.merge(&workers[1]).status.code(), Some(1));
    repo.assert_unmerged("budget.txt\0");
    fs::write(repo.integration.join("budget.txt"), "8\n").unwrap();
    repo.git(&repo.integration, ["add", "--", "budget.txt"])
        .ok();
    repo.git(
        &repo.integration,
        ["commit", "-m", "reconcile both fixture budget increases"],
    )
    .ok();
    repo.assert_unmerged("");
    assert_eq!(read(&repo.integration, "budget.txt"), "8\n");
    assert_check(repo.check_and_promote(), 0, 2, 8);
    repo.assert_promoted(&workers);
    repo.cleanup();
}

#[test]
fn clean_merge_with_regression_is_not_promoted() {
    let repo = Repo::create();
    let workers = repo.workers([("alpha.txt", "3"), ("beta.txt", "3")], false);
    assert_check(repo.check(&repo.alpha), 0, 4, 5);
    assert_check(repo.check(&repo.beta), 0, 4, 5);
    for revision in &workers {
        repo.merge(revision).ok();
        repo.assert_unmerged("");
    }
    assert_check(repo.check_and_promote(), 1, 6, 5);
    repo.assert_main_unchanged();
    assert_check(repo.check(&repo.main), 0, 2, 5);
    println!(
        "regression: both isolated tests and merge pass; integration test exits 1; main stays at base"
    );
    repo.cleanup();
}

#[test]
fn space_unicode_path_canonical_and_safe_remove_refuses_untracked() {
    // P06-F01: fixture root contains a space and non-ASCII; /tmp is a symlink to /private/tmp on macOS.
    let repo = Repo::create_with_prefix("emza p06 é ");
    let literal = repo.dir.path().to_path_buf();
    assert!(literal.to_str().unwrap().contains("emza p06 é "));
    assert_ne!(
        literal, repo.root,
        "canonical root differs from the /tmp spelling"
    );
    assert!(repo.root.starts_with("/private/tmp"));
    let workers = repo.workers([("alpha.txt", "2"), ("beta.txt", "3")], true);
    // Git reports canonical paths; a raw string compare with the /tmp spelling is wrong.
    let listed = repo.list_worktrees();
    assert!(listed.contains(&repo.alpha));
    assert!(!listed.iter().any(|path| path.starts_with(&literal)));
    for revision in &workers {
        repo.merge(revision).ok();
    }
    assert_check(repo.check_and_promote(), 0, 5, 5);
    repo.assert_promoted(&workers);
    // P06-F02: an untracked file blocks removal under the porcelain rule; --force is never used.
    let scratch = repo.beta.join("untracked.tmp");
    fs::write(&scratch, "keep\n").unwrap();
    assert!(!repo.safe_remove(&repo.beta));
    assert_eq!(fs::read_to_string(&scratch).unwrap(), "keep\n");
    assert_eq!(repo.list_worktrees().len(), 4);
    fs::remove_file(&scratch).unwrap();
    assert!(repo.safe_remove(&repo.beta));
    assert!(!repo.beta.exists());
    for path in [&repo.integration, &repo.alpha] {
        repo.git(&repo.main, ["worktree", "remove", path.to_str().unwrap()])
            .ok();
    }
    assert_eq!(repo.list_worktrees(), std::slice::from_ref(&repo.main));
    repo.dir.close().unwrap();
}
