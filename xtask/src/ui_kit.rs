//! `cargo xtask check-ui-kit` (ADR-0017): views use Rune kit components for every pattern the kit
//! already ships. Scans the non-test `.rs` files under [`SCAN_ROOTS`] for hand-drawn patterns
//! ([`RULES`]) and compares the hits per (file, rule) with the ratchet baseline in
//! `docs/ui/rune-kit-gap-audit.md` (fenced block `kit-baseline`):
//!
//! - more hits than the baseline: `NEW`, with each line and the kit replacement;
//! - fewer hits: `STALE`, so the migrating diff lowers the baseline and it only goes down;
//! - a line ending in `// kit-gap: GAP-NN`, or right under a comment line holding it, is exempt
//!   when `GAP-NN` is declared in block `kit-gaps`; an undeclared ID is `UNKNOWN-GAP`.
//!
//! Lines inside `#[cfg(test)] mod … { … }` and files named `tests.rs`, `tests_*.rs`, `*_tests.rs`
//! are not scanned: tests may build any tree they need to probe the views.
//! Self-test: `--inject PATH:CODE` appends the line CODE to PATH before the scan.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Directories scanned, relative to the workspace root.
pub const SCAN_ROOTS: [&str; 2] = ["apps/desktop/src", "crates/design-system/src"];
/// Holds the `kit-gaps` and `kit-baseline` blocks.
pub const AUDIT_DOC: &str = "docs/ui/rune-kit-gap-audit.md";

const MARKER: &str = "kit-gap:";

/// Roles that the kit's controls and overlays already carry; setting one by hand means the
/// control itself is hand-drawn (or a kit element is being re-purposed).
const INTERACTIVE_ROLES: [&str; 13] = [
    "button", "checkbox", "dialog", "listbox", "menu", "menuitem", "option", "radio", "slider",
    "switch", "tab", "tablist", "tooltip",
];

#[derive(Debug)]
struct Rule {
    id: &'static str,
    hint: &'static str,
    matches: fn(&str) -> bool,
}

const RULES: [Rule; 5] = [
    Rule {
        id: "raw-text-input",
        hint: "kit::TextInput / kit::TextField, multi-line kit::TextArea::new(..).plain().auto_grow(..)",
        matches: |code| free_call(code, "text_input("),
    },
    Rule {
        id: "hand-modal",
        hint: "kit::Dialog / Popover / Menu mounted with kit::root",
        matches: |code| code.contains(".modal("),
    },
    Rule {
        id: "hand-scrim",
        hint: "kit overlays draw their own scrim (kit::root)",
        matches: |code| free_call(code, "scrim(") || free_call(code, "scrim_tx("),
    },
    Rule {
        id: "abs-overlay",
        hint: "floating content is a kit overlay (Popover, Menu, Dialog, HoverCard) mounted with kit::root",
        matches: |code| code.contains(".absolute("),
    },
    Rule {
        id: "hand-role",
        hint: "use the kit control that owns the role: Button, TabStrip, Switch, Checkbox, Menu, Dialog, List",
        matches: hand_role,
    },
];

/// `name` called as a free function: not a method and not the tail of a longer identifier.
fn free_call(code: &str, name: &str) -> bool {
    code.match_indices(name).any(|(i, _)| {
        code[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
    })
}

fn hand_role(code: &str) -> bool {
    INTERACTIVE_ROLES
        .iter()
        .any(|role| code.contains(&format!(".role(\"{role}\")")))
}

/// Code part of a line: everything before a `//` that is not inside a string literal.
fn code_part(line: &str) -> &str {
    let mut in_str = false;
    let mut escaped = false;
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            _ if escaped => escaped = false,
            b'\\' if in_str => escaped = true,
            b'"' => in_str = !in_str,
            b'/' if !in_str && bytes.get(i + 1) == Some(&b'/') => return &line[..i],
            _ => {}
        }
    }
    line
}

/// `GAP-NN` after the marker in `text`, if any.
fn gap_id(text: &str) -> Option<&str> {
    let rest = text.split_once(MARKER)?.1.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

pub fn is_test_file(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    rel.contains("/tests/")
        || name == "tests.rs"
        || (name.starts_with("tests_") && name.ends_with(".rs"))
        || name.ends_with("_tests.rs")
}

/// One pattern hit in a source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub path: String,
    pub line: usize,
    pub rule: &'static str,
    pub gap: Option<String>,
    pub text: String,
}

/// Hits in one file's source; `path` is only copied into the results.
pub fn scan_source(path: &str, src: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let mut test_mod_indent: Option<usize> = None;
    let mut cfg_test = false;
    let mut pending_gap: Option<String> = None;
    for (n, line) in src.lines().enumerate() {
        let trimmed = line.trim();
        let indent = line.len() - line.trim_start().len();
        if let Some(depth) = test_mod_indent {
            if trimmed == "}" && indent == depth {
                test_mod_indent = None;
            }
            continue;
        }
        if trimmed == "#[cfg(test)]" {
            cfg_test = true;
            continue;
        }
        if cfg_test {
            cfg_test = false;
            if trimmed.starts_with("mod ") && trimmed.ends_with('{') {
                test_mod_indent = Some(indent);
                continue;
            }
        }
        let code = code_part(line);
        if code.trim().is_empty() {
            // A comment line: its marker covers the next code line.
            pending_gap = gap_id(trimmed).map(str::to_owned);
            continue;
        }
        let gap = gap_id(&line[code.len()..])
            .map(str::to_owned)
            .or(pending_gap.take());
        for rule in &RULES {
            if (rule.matches)(code) {
                hits.push(Hit {
                    path: path.to_owned(),
                    line: n + 1,
                    rule: rule.id,
                    gap: gap.clone(),
                    text: trimmed.to_owned(),
                });
            }
        }
    }
    hits
}

/// Fenced block `kit-gaps`: `GAP-NN description`; `kit-baseline`: `path rule count slice`.
#[derive(Debug, Default)]
pub struct Audit {
    pub gaps: BTreeSet<String>,
    pub baseline: BTreeMap<(String, String), (usize, String)>,
}

/// Whether the fenced block `name` is in the document at all (an empty `kit-baseline` is the goal of
/// the migration, M2-T31, and must not read as a missing block). An empty `kit-gaps` block is accepted
/// too; it still fails closed: every `// kit-gap:` marker is then an `UNKNOWN-GAP`.
fn has_block(doc: &str, name: &str) -> bool {
    let open = format!("```{name}");
    doc.lines().any(|raw| raw.trim_end() == open)
}

fn block<'a>(doc: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("```{name}");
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

impl Audit {
    pub fn parse(doc: &str) -> Result<Audit, String> {
        let mut audit = Audit::default();
        for line in block(doc, "kit-gaps") {
            let id = line.split_whitespace().next().unwrap_or_default();
            if !id.starts_with("GAP-") {
                return Err(format!("kit-gaps: invalid line {line:?}"));
            }
            audit.gaps.insert(id.to_owned());
        }
        for line in block(doc, "kit-baseline") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let [path, rule, count, slice] = parts[..] else {
                return Err(format!(
                    "kit-baseline: expected `path rule count slice`, got {line:?}"
                ));
            };
            if !RULES.iter().any(|r| r.id == rule) {
                return Err(format!("kit-baseline: unknown rule {rule:?}"));
            }
            let count: usize = count
                .parse()
                .map_err(|_| format!("kit-baseline: bad count in {line:?}"))?;
            let key = (path.to_owned(), rule.to_owned());
            if audit
                .baseline
                .insert(key, (count, slice.to_owned()))
                .is_some()
            {
                return Err(format!("kit-baseline: duplicate entry {line:?}"));
            }
        }
        if !has_block(doc, "kit-gaps") || !has_block(doc, "kit-baseline") {
            return Err(format!("{AUDIT_DOC}: missing kit-gaps/kit-baseline block"));
        }
        Ok(audit)
    }
}

fn hint(rule: &str) -> &'static str {
    RULES.iter().find(|r| r.id == rule).map_or("", |r| r.hint)
}

/// Failures for `hits` against `audit`; empty means clean.
pub fn check(audit: &Audit, hits: &[Hit]) -> Vec<String> {
    let mut errors = Vec::new();
    let mut counted: BTreeMap<(String, String), Vec<&Hit>> = BTreeMap::new();
    for hit in hits {
        match &hit.gap {
            Some(id) if audit.gaps.contains(id) => {}
            Some(id) => errors.push(format!(
                "UNKNOWN-GAP {}:{} {id} is not declared in {AUDIT_DOC} kit-gaps",
                hit.path, hit.line
            )),
            None => counted
                .entry((hit.path.clone(), hit.rule.to_owned()))
                .or_default()
                .push(hit),
        }
    }
    let keys: BTreeSet<&(String, String)> = counted.keys().chain(audit.baseline.keys()).collect();
    for key in keys {
        let found = counted.get(key).map_or(&[][..], Vec::as_slice);
        let (allowed, slice) = audit
            .baseline
            .get(key)
            .map_or((0, "-"), |(n, s)| (*n, s.as_str()));
        let (path, rule) = key;
        if found.len() > allowed {
            errors.push(format!(
                "NEW {path} {rule}: {} hits, baseline {allowed}. Use {}; a real kit gap needs \
                 `// kit-gap: GAP-NN` (ADR-0017)",
                found.len(),
                hint(rule)
            ));
            for hit in found {
                errors.push(format!("    {}:{}: {}", hit.path, hit.line, hit.text));
            }
        } else if found.len() < allowed {
            errors.push(format!(
                "STALE {path} {rule}: {} hits, baseline {allowed} ({slice}). Lower the baseline \
                 in {AUDIT_DOC}",
                found.len()
            ));
        }
    }
    errors
}

fn collect(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
            .path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

/// `check-ui-kit [--inject PATH:CODE]...` from the workspace `root`.
pub fn run(root: &Path, args: &[String], usage: fn() -> String) -> Result<bool, String> {
    let mut inject: Vec<(String, String)> = Vec::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or_else(usage)?;
        let (path, code) = value.split_once(':').ok_or_else(usage)?;
        if flag != "--inject" {
            return Err(usage());
        }
        inject.push((path.to_owned(), code.to_owned()));
    }
    let doc_path = root.join(AUDIT_DOC);
    let doc = std::fs::read_to_string(&doc_path)
        .map_err(|e| format!("cannot read {}: {e}", doc_path.display()))?;
    let audit = Audit::parse(&doc)?;
    let mut files = Vec::new();
    for dir in SCAN_ROOTS {
        collect(&root.join(dir), &mut files)?;
    }
    files.sort();
    let mut hits = Vec::new();
    let mut scanned = 0usize;
    for file in &files {
        let rel = file
            .strip_prefix(root)
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/");
        if is_test_file(&rel) {
            continue;
        }
        let mut src = std::fs::read_to_string(file)
            .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        for (path, code) in &inject {
            if *path == rel {
                println!("INJECT {rel}: {code}");
                src.push('\n');
                src.push_str(code);
            }
        }
        scanned += 1;
        hits.extend(scan_source(&rel, &src));
    }
    for (path, _) in &inject {
        if !files.iter().any(|f| f.ends_with(path)) {
            return Err(format!("--inject: {path} is not a scanned file"));
        }
    }
    let errors = check(&audit, &hits);
    for e in &errors {
        println!("FAIL {e}");
    }
    if errors.is_empty() {
        let exempt = hits.iter().filter(|h| h.gap.is_some()).count();
        println!(
            "OK check-ui-kit: {scanned} files, {} baseline hits in {} entries, {exempt} kit-gap \
             exemptions, {} gaps declared",
            hits.len() - exempt,
            audit.baseline.len(),
            audit.gaps.len()
        );
    }
    Ok(errors.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "```kit-gaps\nGAP-01 chat bubble\n```\n\
```kit-baseline\napp/a.rs hand-modal 1 T25\n```\n";

    fn audit() -> Audit {
        Audit::parse(DOC).expect("audit doc")
    }

    #[test]
    fn flags_each_hand_drawn_pattern() {
        let src = "let f = text_input(&d, s);\nc.modal(true, close)\nlet s = scrim(\"k\", close);\n\
                   x.absolute(0.0, 0.0)\nrow().role(\"button\")\n";
        let rules: Vec<_> = scan_source("a.rs", src).iter().map(|h| h.rule).collect();
        assert_eq!(
            rules,
            [
                "raw-text-input",
                "hand-modal",
                "hand-scrim",
                "abs-overlay",
                "hand-role"
            ]
        );
    }

    #[test]
    fn ignores_kit_calls_comments_and_test_modules() {
        let src = "kit::TextInput::new(&d).build(&k)\n// c.modal(true, x)\n\
                   foo(); // x.absolute(0.0, 0.0)\nmy_text_input(x)\nrow().role(\"heading\")\n\
                   dialog.scrim(color)\n#[cfg(test)]\nmod tests {\n    fn t() { c.modal(true, x); }\n}\n";
        assert!(scan_source("a.rs", src).is_empty());
    }

    #[test]
    fn skips_test_files() {
        assert!(is_test_file("apps/desktop/src/shell/tests_t19.rs"));
        assert!(is_test_file("crates/design-system/src/system_tests.rs"));
        assert!(is_test_file("crates/design-system/src/components/tests.rs"));
        assert!(!is_test_file("apps/desktop/src/shell/view.rs"));
    }

    #[test]
    fn baseline_holds_and_ratchets_both_ways() {
        let one = scan_source("app/a.rs", "c.modal(true, x)\n");
        assert!(check(&audit(), &one).is_empty());

        let two = scan_source("app/a.rs", "c.modal(true, x)\nd.modal(true, y)\n");
        let errs = check(&audit(), &two);
        assert!(
            errs[0].starts_with("NEW app/a.rs hand-modal: 2 hits"),
            "{errs:?}"
        );

        let errs = check(&audit(), &[]);
        assert!(
            errs[0].starts_with("STALE app/a.rs hand-modal: 0 hits"),
            "{errs:?}"
        );
    }

    #[test]
    fn new_file_without_baseline_fails() {
        let hits = scan_source("app/b.rs", "let f = text_input(&d, s);\n");
        let errs = check(&audit(), &hits);
        assert!(
            errs.iter()
                .any(|e| e.starts_with("NEW app/b.rs raw-text-input")),
            "{errs:?}"
        );
    }

    #[test]
    fn declared_gap_marker_exempts_and_unknown_one_fails() {
        let src = "c.modal(true, x)\nrow().role(\"button\") // kit-gap: GAP-01\n\
                   // kit-gap: GAP-01 bubble has no kit twin\nrow().role(\"button\")\n";
        let hits = scan_source("app/a.rs", src);
        assert_eq!(hits.iter().filter(|h| h.gap.is_some()).count(), 2);
        assert!(check(&audit(), &hits).is_empty());

        let hits = scan_source(
            "app/a.rs",
            "c.modal(true, x)\nx.absolute(0.0, 0.0) // kit-gap: GAP-99\n",
        );
        let errs = check(&audit(), &hits);
        assert!(
            errs[0].starts_with("UNKNOWN-GAP app/a.rs:2 GAP-99"),
            "{errs:?}"
        );
    }

    /// M2-T31: the migration's goal is an empty `kit-baseline`; the block is still there, so it
    /// parses (and a missing block is still an error).
    #[test]
    fn an_empty_baseline_block_is_valid_and_a_missing_one_is_not() {
        let empty = "```kit-gaps\nGAP-01 x\n```\n```kit-baseline\n# file rule count slice\n```\n";
        let audit = Audit::parse(empty).expect("an empty baseline parses");
        assert!(audit.baseline.is_empty());
        assert!(Audit::parse("```kit-gaps\nGAP-01 x\n```\n").is_err());
        assert!(
            Audit::parse("```kit-baseline\n```\n").is_err(),
            "no gaps block"
        );
        // An empty baseline allows nothing: a real hit is still reported as NEW.
        let hit = Hit {
            path: "app/a.rs".into(),
            line: 3,
            rule: "hand-modal",
            gap: None,
            text: "c.modal(true, x)".into(),
        };
        let errs = check(&audit, &[hit]);
        assert!(
            errs.iter()
                .any(|e| e.starts_with("NEW app/a.rs hand-modal: 1 hits, baseline 0")),
            "{errs:?}"
        );
    }

    #[test]
    fn rejects_malformed_audit_blocks() {
        assert!(Audit::parse("```kit-gaps\nGAP-01 x\n```\n").is_err());
        let bad_rule = "```kit-gaps\nGAP-01 x\n```\n```kit-baseline\na.rs nope 1 T25\n```\n";
        assert!(Audit::parse(bad_rule).is_err());
        let dup = "```kit-gaps\nGAP-01 x\n```\n```kit-baseline\na.rs hand-modal 1 T25\n\
                   a.rs hand-modal 2 T25\n```\n";
        assert!(Audit::parse(dup).is_err());
    }
}
