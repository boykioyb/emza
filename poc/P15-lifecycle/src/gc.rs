//! Safe worktree GC: dry-run plan -> explicit authorization (plan id) -> apply -> verify.
//! A worktree is protected (never collected) if it has a live lease, is a declared dependency of a live lease,
//! has uncommitted changes, or has commits not in the base branch. `git worktree remove` is used WITHOUT --force,
//! so git itself is a second line of defence against deleting dirty trees.
use crate::sys;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub path: PathBuf,
    pub branch: String,
    pub head: String,
}

#[derive(Debug, Default)]
pub struct Plan {
    pub collect: Vec<Item>,
    /// (name, reason) for every worktree that is kept
    pub keep: Vec<(String, String)>,
    pub id: String,
}

fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).trim_end().to_string())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

struct Lease {
    pid: Option<u32>,
    depends: Vec<String>,
}
fn read_lease(p: &Path) -> Lease {
    let t = std::fs::read_to_string(p).unwrap_or_default();
    let mut l = Lease {
        pid: None,
        depends: vec![],
    };
    for line in t.lines() {
        if let Some(v) = line.strip_prefix("pid=") {
            l.pid = v.trim().parse().ok();
        } else if let Some(v) = line.strip_prefix("depends=") {
            l.depends.push(v.trim().to_string());
        }
    }
    l
}

fn fnv(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// Dry run: nothing is modified. `wt_root` holds the worktrees, `leases` holds `<name>.lease` files, `base` is the base branch.
pub fn plan(repo: &Path, wt_root: &Path, leases: &Path, base: &str) -> Result<Plan, String> {
    let list = git(repo, &["worktree", "list", "--porcelain"])?;
    let mut live: Vec<String> = vec![];
    let mut dep_of: Vec<(String, String)> = vec![];
    if let Ok(rd) = std::fs::read_dir(leases) {
        for e in rd.flatten() {
            let n = e
                .file_name()
                .to_string_lossy()
                .trim_end_matches(".lease")
                .to_string();
            let l = read_lease(&e.path());
            if l.pid.is_some_and(sys::alive) {
                live.push(n.clone());
                dep_of.extend(l.depends.into_iter().map(|d| (d, n.clone())));
            }
        }
    }
    let mut p = Plan::default();
    let (mut path, mut head, mut branch) = (None::<PathBuf>, String::new(), String::new());
    let mut blocks: Vec<(PathBuf, String, String)> = vec![];
    for line in list.lines().chain(std::iter::once("")) {
        if let Some(v) = line.strip_prefix("worktree ") {
            path = Some(PathBuf::from(v));
        } else if let Some(v) = line.strip_prefix("HEAD ") {
            head = v.into();
        } else if let Some(v) = line.strip_prefix("branch refs/heads/") {
            branch = v.into();
        } else if line.is_empty()
            && let Some(pa) = path.take()
        {
            blocks.push((pa, std::mem::take(&mut head), std::mem::take(&mut branch)));
        }
    }
    let root = std::fs::canonicalize(wt_root).map_err(|e| e.to_string())?;
    for (pa, head, branch) in blocks {
        let Ok(cp) = std::fs::canonicalize(&pa) else {
            continue;
        };
        if !cp.starts_with(&root) {
            continue; // the main checkout and anything outside the managed root is never touched
        }
        let name = cp.file_name().unwrap().to_string_lossy().to_string();
        let reason = if live.contains(&name) {
            Some("live_lease".to_string())
        } else if let Some((_, by)) = dep_of.iter().find(|(d, _)| *d == name) {
            Some(format!("dependency_of:{by}"))
        } else if !git(&cp, &["status", "--porcelain"])?.is_empty() {
            Some("dirty".into())
        } else if branch.is_empty() {
            Some("detached_head".into())
        } else if git(repo, &["rev-list", "--count", &format!("{base}..{branch}")])? != "0" {
            Some("unmerged_commits".into())
        } else {
            None
        };
        match reason {
            Some(r) => p.keep.push((name, r)),
            None => p.collect.push(Item {
                name,
                path: cp,
                branch,
                head,
            }),
        }
    }
    p.collect.sort_by(|a, b| a.name.cmp(&b.name));
    p.keep.sort();
    let desc: String = p
        .collect
        .iter()
        .map(|i| format!("{}@{};", i.name, i.head))
        .collect();
    p.id = fnv(&desc);
    Ok(p)
}

#[derive(Debug)]
pub struct Report {
    pub removed: Vec<String>,
    pub verified: bool,
}

/// Apply a plan. `authorized_id` must equal the id of a freshly recomputed plan: if anything changed since the
/// dry run (a lease appeared, a tree got dirty, a new orphan showed up) the apply is refused, not narrowed.
pub fn apply(
    repo: &Path,
    wt_root: &Path,
    leases: &Path,
    base: &str,
    authorized_id: &str,
) -> Result<Report, String> {
    let p = plan(repo, wt_root, leases, base)?;
    if p.id != authorized_id {
        return Err(format!(
            "plan changed since dry-run (authorized {authorized_id}, now {}): refusing",
            p.id
        ));
    }
    let mut removed = vec![];
    for it in &p.collect {
        git(repo, &["worktree", "remove", it.path.to_str().unwrap()])?; // no --force
        git(repo, &["branch", "-d", &it.branch])?;
        removed.push(it.name.clone());
    }
    // verify: collected ones are gone from git and disk; kept ones are still present
    let after = git(repo, &["worktree", "list", "--porcelain"])?;
    let gone = p
        .collect
        .iter()
        .all(|i| !i.path.exists() && !after.contains(i.path.to_str().unwrap()));
    let kept_ok = p.keep.iter().all(|(n, _)| wt_root.join(n).exists());
    Ok(Report {
        removed,
        verified: gone && kept_ok,
    })
}
