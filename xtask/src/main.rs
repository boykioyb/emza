//! Repository tooling. `cargo xtask check-architecture` compares the real workspace
//! (`cargo metadata --no-deps`) with `docs/architecture/dependency-graph.md` §1.3–1.5:
//!
//! 1. every workspace package maps to a declared node (`emza-<node>` or `xtask`);
//! 2. every internal normal/build edge is declared in `deps crate`;
//! 3. no edge (any kind, dev included) breaks a `deps forbid` rule;
//! 4. no cycle among normal/build edges;
//! 5. external normal/build deps respect `deps external` allow/deny;
//! 6. every member inherits workspace lints and has a README (ADR-0016 skeleton condition).
//!
//! Self-test: `--inject A:B` adds an internal edge, `--inject-ext A:CRATE` an external one;
//! a forbidden injection must make the command exit 1.
//!
//! `cargo xtask check-ui-kit` (ADR-0017) blocks new hand-drawn UI patterns the Rune kit already
//! ships; see [`ui_kit`].
//! Exit codes: 0 clean, 1 violations, 2 usage or IO error.

mod ui_kit;

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Graph = BTreeMap<String, BTreeSet<String>>;

/// One `deps forbid` line: (text, from, to, except).
type ForbidRule = (String, BTreeSet<String>, BTreeSet<String>, BTreeSet<String>);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::from(2)
        }
    }
}

fn usage() -> String {
    "usage: cargo xtask check-architecture [--inject A:B]... [--inject-ext A:CRATE]...\n       \
     cargo xtask check-ui-kit [--inject PATH:CODE]..."
        .to_owned()
}

fn run(args: &[String]) -> Result<bool, String> {
    let Some((cmd, rest)) = args.split_first() else {
        return Err(usage());
    };
    match cmd.as_str() {
        "check-architecture" => check_architecture(rest),
        "check-ui-kit" => ui_kit::run(&workspace_root()?, rest, usage),
        _ => Err(usage()),
    }
}

fn check_architecture(rest: &[String]) -> Result<bool, String> {
    let mut inject = Vec::new();
    let mut inject_ext = Vec::new();
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        let edge = it.next().ok_or_else(usage)?;
        let (a, b) = edge.split_once(':').ok_or_else(usage)?;
        match flag.as_str() {
            "--inject" => inject.push((a.to_owned(), b.to_owned())),
            "--inject-ext" => inject_ext.push((a.to_owned(), b.to_owned())),
            _ => return Err(usage()),
        }
    }
    let root = workspace_root()?;
    let doc_path = root.join("docs/architecture/dependency-graph.md");
    let doc = std::fs::read_to_string(&doc_path)
        .map_err(|e| format!("cannot read {}: {e}", doc_path.display()))?;
    let policy = Policy::parse(&doc)?;
    let ws = Workspace::load(&root)?;
    let mut actual = ws.clone();
    for (a, b) in inject {
        println!("INJECT {a} -> {b}");
        actual.internal.entry(a).or_default().insert(b);
    }
    for (a, x) in inject_ext {
        println!("INJECT-EXT {a} -> {x}");
        actual.external.entry(a).or_default().insert(x);
    }
    let errors = check(&policy, &actual);
    for e in &errors {
        println!("FAIL {e}");
    }
    if errors.is_empty() {
        println!(
            "OK check-architecture: {} crates, {} internal edges, {} external edges",
            actual.nodes.len(),
            actual.internal.values().map(BTreeSet::len).sum::<usize>(),
            actual.external.values().map(BTreeSet::len).sum::<usize>()
        );
    }
    Ok(errors.is_empty())
}

fn workspace_root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask has no parent directory".to_owned())
}

/// Parsed `deps crate|groups|forbid|external` blocks.
#[derive(Debug, Default)]
struct Policy {
    crate_edges: Graph,
    groups: Graph,
    forbid: Vec<ForbidRule>,
    external: Vec<(bool, String, BTreeSet<String>)>,
}

fn block_lines<'a>(doc: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("```deps {name}");
    let mut out = Vec::new();
    let mut inside = false;
    for raw in doc.lines() {
        if !inside {
            inside = raw.trim_end() == open;
            continue;
        }
        if raw.starts_with("```") {
            inside = false;
            continue;
        }
        let line = raw.split('#').next().unwrap_or("").trim();
        if !line.is_empty() {
            out.push(line);
        }
    }
    out
}

fn adjacency(lines: &[&str], label: &str) -> Result<Graph, String> {
    let mut g = Graph::new();
    for line in lines {
        let (name, deps) = line
            .split_once(':')
            .ok_or_else(|| format!("{label}: invalid line {line:?}"))?;
        let deps = deps
            .split_whitespace()
            .map(|d| d.trim_start_matches('~').to_owned());
        g.insert(name.trim().to_owned(), deps.collect());
    }
    Ok(g)
}

impl Policy {
    fn parse(doc: &str) -> Result<Policy, String> {
        let crate_edges = adjacency(&block_lines(doc, "crate"), "crate")?;
        let groups = adjacency(&block_lines(doc, "groups"), "groups")?;
        if crate_edges.is_empty() || groups.is_empty() {
            return Err("dependency-graph.md: missing deps crate/groups block".to_owned());
        }
        let mut p = Policy {
            crate_edges,
            groups,
            ..Policy::default()
        };
        for line in block_lines(doc, "forbid") {
            let (lhs, rhs) = line
                .split_once("->")
                .ok_or_else(|| format!("forbid: missing '->' in {line:?}"))?;
            let (rhs, exc) = rhs.split_once(" except ").unwrap_or((rhs, ""));
            let rule = (
                line.to_owned(),
                p.expand(lhs)?,
                p.expand(rhs)?,
                p.expand(exc)?,
            );
            p.forbid.push(rule);
        }
        for line in block_lines(doc, "external") {
            let (head, who) = line
                .split_once(':')
                .ok_or_else(|| format!("external: invalid line {line:?}"))?;
            let mut head = head.split_whitespace();
            let allow = match head.next() {
                Some("allow") => true,
                Some("deny") => false,
                _ => return Err(format!("external: invalid line {line:?}")),
            };
            let krate = head
                .next()
                .ok_or_else(|| format!("external: invalid line {line:?}"))?;
            let who = p.expand(who)?;
            p.external.push((allow, krate.to_owned(), who));
        }
        Ok(p)
    }

    fn expand(&self, tokens: &str) -> Result<BTreeSet<String>, String> {
        let mut out = BTreeSet::new();
        for t in tokens.split_whitespace() {
            if t == "*" {
                out.extend(self.crate_edges.keys().cloned());
            } else if let Some(members) = self.groups.get(t) {
                out.extend(members.iter().cloned());
            } else if self.crate_edges.contains_key(t) {
                out.insert(t.to_owned());
            } else {
                return Err(format!("dependency-graph.md: unknown name {t:?}"));
            }
        }
        Ok(out)
    }
}

/// Real workspace edges, by graph node name.
#[derive(Debug, Default, Clone)]
struct Workspace {
    nodes: BTreeMap<String, PathBuf>,
    internal: Graph,
    dev_internal: Graph,
    external: Graph,
    unmapped: Vec<String>,
}

fn node_of(package: &str) -> Option<String> {
    if package == "xtask" {
        return Some(package.to_owned());
    }
    package.strip_prefix("emza-").map(str::to_owned)
}

impl Workspace {
    fn load(root: &Path) -> Result<Workspace, String> {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
        let out = Command::new(cargo)
            .args([
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--offline",
            ])
            .current_dir(root)
            .output()
            .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "cargo metadata failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let meta: Value =
            serde_json::from_slice(&out.stdout).map_err(|e| format!("bad metadata: {e}"))?;
        let packages = meta["packages"]
            .as_array()
            .ok_or_else(|| "metadata has no packages".to_owned())?;
        let mut ws = Workspace::default();
        let names: BTreeSet<&str> = packages.iter().filter_map(|p| p["name"].as_str()).collect();
        for p in packages {
            let name = p["name"].as_str().unwrap_or_default();
            let Some(node) = node_of(name) else {
                ws.unmapped.push(name.to_owned());
                continue;
            };
            let manifest = PathBuf::from(p["manifest_path"].as_str().unwrap_or_default());
            ws.nodes.insert(node.clone(), manifest);
            for d in p["dependencies"].as_array().into_iter().flatten() {
                let dep = d["name"].as_str().unwrap_or_default();
                let dev = d["kind"].as_str() == Some("dev");
                let internal = names.contains(dep);
                let target = match (internal, node_of(dep)) {
                    (true, Some(n)) => n,
                    (true, None) => {
                        ws.unmapped.push(dep.to_owned());
                        continue;
                    }
                    (false, _) => dep.to_owned(),
                };
                let graph = match (internal, dev) {
                    (true, false) => &mut ws.internal,
                    (true, true) => &mut ws.dev_internal,
                    (false, false) => &mut ws.external,
                    (false, true) => continue,
                };
                graph.entry(node.clone()).or_default().insert(target);
            }
        }
        Ok(ws)
    }
}

fn check(p: &Policy, ws: &Workspace) -> Vec<String> {
    let mut errors = Vec::new();
    for name in &ws.unmapped {
        errors.push(format!("package {name} is not named emza-<node> or xtask"));
    }
    for (node, manifest) in &ws.nodes {
        if !p.crate_edges.contains_key(node) {
            errors.push(format!("crate {node} is not declared in deps crate"));
        }
        let dir = manifest.parent().unwrap_or(Path::new("."));
        if !dir.join("README.md").is_file() {
            errors.push(format!("crate {node} has no README.md (ADR-0016)"));
        }
        let text = std::fs::read_to_string(manifest).unwrap_or_default();
        if !text.contains("[lints]\nworkspace = true") {
            errors.push(format!(
                "crate {node} does not inherit [lints] workspace = true"
            ));
        }
    }
    let empty = BTreeSet::new();
    for (a, deps) in &ws.internal {
        let declared = p.crate_edges.get(a).unwrap_or(&empty);
        for z in deps {
            if !declared.contains(z) {
                errors.push(format!(
                    "UNDECLARED {a} -> {z} (add it to deps crate or remove the dependency)"
                ));
            }
        }
    }
    for graph in [&ws.internal, &ws.dev_internal] {
        for (a, deps) in graph {
            for z in deps {
                for (rule, l, r, e) in &p.forbid {
                    if a != z && l.contains(a) && r.contains(z) && !e.contains(z) {
                        errors.push(format!("FORBIDDEN {a} -> {z} (rule: {rule})"));
                    }
                }
            }
        }
    }
    if let Some(cycle) = find_cycle(&ws.internal) {
        errors.push(format!("CYCLE {}", cycle.join(" -> ")));
    }
    for (node, deps) in &ws.external {
        for x in deps {
            for (allow, krate, who) in &p.external {
                if krate != x {
                    continue;
                }
                if *allow && !who.contains(node) {
                    errors.push(format!("EXTERNAL {node} -> {x} (only {who:?} may use it)"));
                }
                if !*allow && who.contains(node) {
                    errors.push(format!("EXTERNAL {node} -> {x} (denied)"));
                }
            }
        }
    }
    errors
}

fn find_cycle(g: &Graph) -> Option<Vec<String>> {
    fn visit(
        n: &str,
        g: &Graph,
        stack: &mut Vec<String>,
        done: &mut BTreeSet<String>,
    ) -> Option<Vec<String>> {
        if let Some(i) = stack.iter().position(|s| s == n) {
            let mut c = stack[i..].to_vec();
            c.push(n.to_owned());
            return Some(c);
        }
        if done.contains(n) {
            return None;
        }
        stack.push(n.to_owned());
        for d in g.get(n).into_iter().flatten() {
            if let Some(c) = visit(d, g, stack, done) {
                return Some(c);
            }
        }
        stack.pop();
        done.insert(n.to_owned());
        None
    }
    let mut done = BTreeSet::new();
    for n in g.keys() {
        if let Some(c) = visit(n, g, &mut Vec::new(), &mut done) {
            return Some(c);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "```deps crate\ndomain:\napplication: domain\nstorage: application domain\n```\n\
```deps groups\npure: domain\ncore: application\ncapability: storage\n```\n\
```deps forbid\npure -> *\napplication -> * except domain\n```\n\
```deps external\ndeny tokio: domain\nallow rusqlite: storage\n```\n";

    fn ws(edges: &[(&str, &str)], ext: &[(&str, &str)]) -> Workspace {
        let mut w = Workspace::default();
        for (a, b) in edges {
            w.internal
                .entry((*a).to_owned())
                .or_default()
                .insert((*b).to_owned());
        }
        for (a, x) in ext {
            w.external
                .entry((*a).to_owned())
                .or_default()
                .insert((*x).to_owned());
        }
        w
    }

    #[test]
    fn rejects_forbidden_and_undeclared_edges() {
        let p = Policy::parse(DOC).expect("policy");
        let errs = check(&p, &ws(&[("domain", "storage")], &[]));
        assert!(
            errs.iter()
                .any(|e| e.starts_with("FORBIDDEN domain -> storage")),
            "{errs:?}"
        );
        assert!(
            errs.iter()
                .any(|e| e.starts_with("UNDECLARED domain -> storage")),
            "{errs:?}"
        );
    }

    #[test]
    fn rejects_denied_and_unallowed_external_crates() {
        let p = Policy::parse(DOC).expect("policy");
        let errs = check(
            &p,
            &ws(&[], &[("domain", "tokio"), ("application", "rusqlite")]),
        );
        assert_eq!(errs.len(), 2, "{errs:?}");
    }

    #[test]
    fn detects_cycle() {
        let g = ws(
            &[("application", "storage"), ("storage", "application")],
            &[],
        )
        .internal;
        assert!(find_cycle(&g).is_some());
    }

    #[test]
    fn clean_graph_passes() {
        let p = Policy::parse(DOC).expect("policy");
        let errs = check(
            &p,
            &ws(
                &[("storage", "application"), ("application", "domain")],
                &[("storage", "rusqlite")],
            ),
        );
        assert!(errs.is_empty(), "{errs:?}");
    }
}
