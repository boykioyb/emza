use p07::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_p07-node");
const CANARY: &str = "HIDDEN-REASONING-CANARY-42";
const FAKE: &str = "P07FAKE-secret-3e5b71c9";

fn g(dir: &Path, args: &[&str]) -> String {
    String::from_utf8(git(dir, args, None, None).unwrap())
        .unwrap()
        .trim()
        .to_string()
}

struct Fixture {
    _t: TempDir,
    root: PathBuf,
    repo_a: PathBuf,
    store: PathBuf,
    base: String,
}

/// Repo nguồn ở "node A": base commit, 1 commit đã làm (a.txt), thay đổi chưa commit
/// (plan.txt sửa, b.txt chưa track, 1 file nhị phân). check.sh cần a.txt và b.txt = "ok".
fn fixture() -> Fixture {
    let t = TempDir::new().unwrap();
    let root = t.path().to_path_buf();
    let repo = root.join("node-a-repo");
    fs::create_dir(&repo).unwrap();
    g(&repo, &["init", "--quiet", "-b", "main"]);
    fs::write(repo.join("plan.txt"), "plan v1\n").unwrap();
    fs::write(repo.join("check.sh"), "test \"$(cat a.txt 2>/dev/null)\" = ok && test \"$(cat b.txt 2>/dev/null)\" = ok && echo PASS || { echo FAIL; exit 1; }\n").unwrap();
    g(&repo, &["add", "-A"]);
    g(&repo, &["commit", "--quiet", "-m", "base"]);
    let base = g(&repo, &["rev-parse", "HEAD"]);
    fs::write(repo.join("a.txt"), "ok\n").unwrap();
    g(&repo, &["add", "-A"]);
    g(&repo, &["commit", "--quiet", "-m", "step a"]);
    fs::write(repo.join("plan.txt"), "plan v2 (dở dang)\n").unwrap();
    fs::write(repo.join("b.txt"), "wip\n").unwrap();
    fs::write(repo.join("blob.bin"), [0u8, 159, 146, 150, 255, 0, 1]).unwrap();
    Fixture {
        store: root.join("store"),
        repo_a: repo,
        base,
        root,
        _t: t,
    }
}

fn spec(f: &Fixture, provider: &str, node: &str, account: &str, resume: bool) -> Spec {
    Spec {
        task_id: "task-1".into(),
        version: 3,
        lineage: vec!["worker-1".into()],
        objective: "Làm cho check.sh pass với a.txt và b.txt".into(),
        acceptance: vec!["sh check.sh exit 0".into()],
        completed: vec!["a.txt đã commit".into()],
        remaining: vec!["b.txt phải là ok".into()],
        decisions: vec!["dùng file text thuần, không thêm dependency".into()],
        base_commit: f.base.clone(),
        test_command: vec!["sh".into(), "check.sh".into()],
        node_id: node.into(),
        provider_id: provider.into(),
        account_id: account.into(),
        resume_supported: resume,
        native_session_opaque: Some(format!("opaque-session-{CANARY}")),
        lease_epoch: 7,
    }
}

fn target(provider: &str, node: &str, account: &str, resume: bool) -> Target {
    Target {
        node_id: node.into(),
        provider_id: provider.into(),
        account_id: account.into(),
        resume_supported: resume,
    }
}

/// Một node = 1 process riêng với HOME/TMPDIR riêng.
fn node(f: &Fixture, name: &str) -> Command {
    let home = f.root.join(format!("home-{name}"));
    fs::create_dir_all(&home).unwrap();
    let mut c = Command::new(BIN);
    c.env_clear().env("HOME", &home).env("TMPDIR", &home);
    c
}

fn run_checkpoint(f: &Fixture, s: &Spec) -> (String, u32) {
    let sp = f.root.join("spec.json");
    fs::write(&sp, serde_json::to_vec(s).unwrap()).unwrap();
    let o = node(f, "a")
        .args([
            "checkpoint",
            f.repo_a.to_str().unwrap(),
            f.store.to_str().unwrap(),
            sp.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "checkpoint lỗi: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    (String::from_utf8(o.stdout).unwrap().trim().to_string(), 0)
}

fn run_restore(
    f: &Fixture,
    id: &str,
    dest: &Path,
    t: &Target,
    source: &Path,
) -> Result<Report, String> {
    let tp = f.root.join(format!(
        "target-{}.json",
        dest.file_name().unwrap().to_string_lossy()
    ));
    fs::write(&tp, serde_json::to_vec(t).unwrap()).unwrap();
    let o = node(f, "b")
        .args([
            "restore",
            f.store.to_str().unwrap(),
            id,
            source.to_str().unwrap(),
            dest.to_str().unwrap(),
            tp.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).to_string());
    }
    Ok(serde_json::from_slice(&o.stdout).unwrap())
}

// ---- Acceptance 1: checkpoint chứa objective, acceptance, completed/remaining, decisions, file refs + revision, test result
#[test]
fn checkpoint_has_all_required_fields() {
    let f = fixture();
    let (id, _) = run_checkpoint(&f, &spec(&f, "prov-x", "node-1", "acct-1", true));
    let m = Store::new(&f.store).unwrap().load_checkpoint(&id).unwrap();
    assert!(
        !m.objective.is_empty()
            && !m.acceptance.is_empty()
            && !m.completed.is_empty()
            && !m.remaining.is_empty()
            && !m.decisions.is_empty()
    );
    assert_eq!(m.workspace.base_commit, f.base);
    assert_eq!(
        m.workspace.head_commit,
        g(&f.repo_a, &["rev-parse", "HEAD"])
    );
    assert_ne!(m.workspace.base_commit, m.workspace.head_commit);
    assert!(
        m.workspace.patch_blob.is_some(),
        "thay đổi chưa commit phải có patch"
    );
    // file refs: a.txt (đã commit), plan.txt (sửa, có revision HEAD), b.txt + blob.bin (chưa track, revision rỗng)
    let by = |p: &str| {
        m.files
            .iter()
            .find(|x| x.path == p)
            .unwrap_or_else(|| panic!("thiếu file ref {p}"))
            .clone()
    };
    assert_eq!(
        by("a.txt").revision,
        g(&f.repo_a, &["rev-parse", "HEAD:a.txt"])
    );
    assert_eq!(
        by("plan.txt").revision,
        g(&f.repo_a, &["rev-parse", "HEAD:plan.txt"])
    );
    assert_eq!(by("b.txt").revision, "");
    assert_eq!(
        by("blob.bin").worktree_sha256,
        sha_hex(&[0u8, 159, 146, 150, 255, 0, 1])
    );
    // test result thật: b.txt đang "wip" nên check.sh FAIL (exit 1), ghi đúng, không làm đẹp
    assert_eq!(m.test_result.exit_code, 1);
    let out = String::from_utf8(
        Store::new(&f.store)
            .unwrap()
            .get_blob(&m.test_result.output_blob)
            .unwrap(),
    )
    .unwrap();
    assert!(out.contains("FAIL"));
    assert_eq!(
        (m.task.id.as_str(), m.task.version, m.created_by.lease_epoch),
        ("task-1", 3, 7)
    );
}

// ---- Acceptance 2: khôi phục trên provider/node khác (2 process riêng), goal + code revision khớp, rồi làm tiếp được
#[test]
fn restore_on_other_provider_and_node_matches_goal_and_revision() {
    let f = fixture();
    let s = spec(&f, "prov-x", "node-1", "acct-1", true);
    let (id, _) = run_checkpoint(&f, &s);
    let m = Store::new(&f.store).unwrap().load_checkpoint(&id).unwrap();
    let dest = f.root.join("node-b-workspace");
    let rep = run_restore(
        &f,
        &id,
        &dest,
        &target("prov-y", "node-2", "acct-9", true),
        &f.repo_a,
    )
    .unwrap();
    assert_ne!(
        rep.pid,
        std::process::id(),
        "restore phải chạy ở process khác"
    );
    // code revision khớp
    assert_eq!(rep.head, g(&f.repo_a, &["rev-parse", "HEAD"]));
    assert_eq!(g(&dest, &["rev-parse", "HEAD"]), m.workspace.head_commit);
    assert_eq!(rep.tree_hash, m.workspace.tree_hash);
    assert_eq!(
        fs::read_to_string(dest.join("plan.txt")).unwrap(),
        "plan v2 (dở dang)\n"
    );
    assert_eq!(
        fs::read(dest.join("blob.bin")).unwrap(),
        vec![0u8, 159, 146, 150, 255, 0, 1]
    );
    // goal khớp: prompt chứa nguyên objective/acceptance/remaining
    for need in [
        &m.objective,
        &m.acceptance[0],
        &m.remaining[0],
        &m.workspace.head_commit,
    ] {
        assert!(rep.prompt.contains(need.as_str()), "prompt thiếu: {need}");
    }
    // khác provider/account/node ⇒ portable, không dùng native
    assert!(
        !rep.native_session_used && rep.mode.starts_with("portable"),
        "mode={}",
        rep.mode
    );
    // provider B làm tiếp phần còn lại và đạt tiêu chí
    fs::write(dest.join("b.txt"), "ok\n").unwrap();
    let st = Command::new("sh")
        .arg("check.sh")
        .current_dir(&dest)
        .status()
        .unwrap();
    assert!(st.success());
    // workspace A không bị đụng bởi restore
    assert_eq!(fs::read_to_string(f.repo_a.join("b.txt")).unwrap(), "wip\n");
}

// ---- Acceptance 3: ghi rõ "không chuyển được" và không tuyên bố giữ được
#[test]
fn not_transferable_is_declared_and_never_claimed() {
    let f = fixture();
    let (id, _) = run_checkpoint(&f, &spec(&f, "prov-x", "node-1", "acct-1", true));
    let store = Store::new(&f.store).unwrap();
    let m = store.load_checkpoint(&id).unwrap();
    for r in REQUIRED_NOT_TRANSFERABLE {
        assert!(m.not_transferable.iter().any(|x| x == r));
    }
    // reasoning ẩn / cache mờ không được xuất hiện trong prompt bàn giao
    let rep = run_restore(
        &f,
        &id,
        &f.root.join("b1"),
        &target("prov-y", "node-2", "acct-9", true),
        &f.repo_a,
    )
    .unwrap();
    assert!(
        !rep.prompt.contains(CANARY),
        "native ref/reasoning lọt vào prompt"
    );
    assert!(
        rep.prompt.contains("hidden_reasoning") && rep.prompt.contains("provider_opaque_cache")
    );
    // ma trận native vs portable
    let ok = target("prov-x", "node-1", "acct-1", true);
    assert_eq!(decide(&m, &ok), Mode::Native);
    for (name, t) in [
        ("khác provider", target("prov-y", "node-1", "acct-1", true)),
        ("khác account", target("prov-x", "node-1", "acct-2", true)),
        ("khác node", target("prov-x", "node-2", "acct-1", true)),
        (
            "target không hỗ trợ resume",
            target("prov-x", "node-1", "acct-1", false),
        ),
    ] {
        assert!(
            matches!(decide(&m, &t), Mode::Portable(_)),
            "{name} phải portable"
        );
    }
    // provider không khai resume ⇒ portable dù cùng provider/account/node
    let (id2, _) = run_checkpoint(&f, &spec(&f, "prov-x", "node-1", "acct-1", false));
    let m2 = store.load_checkpoint(&id2).unwrap();
    assert!(matches!(decide(&m2, &ok), Mode::Portable(_)));
    // cùng provider/account/node: native được chọn, nhưng workspace vẫn được verify
    let rep2 = run_restore(&f, &id, &f.root.join("b2"), &ok, &f.repo_a).unwrap();
    assert!(rep2.native_session_used && rep2.mode == "native");
    assert!(!rep2.prompt.contains(CANARY));
    // manifest không khai báo mục không chuyển được ⇒ bị từ chối khi lưu
    let mut bad = m.clone();
    bad.not_transferable.retain(|x| x != "hidden_reasoning");
    assert!(store.save_checkpoint(&bad).is_err());
}

// ---- Toàn vẹn: sửa blob / manifest ⇒ restore từ chối và không để workspace dở dang
#[test]
fn tampering_is_detected_and_leaves_no_workspace() {
    let f = fixture();
    let (id, _) = run_checkpoint(&f, &spec(&f, "prov-x", "node-1", "acct-1", true));
    let store = Store::new(&f.store).unwrap();
    let m = store.load_checkpoint(&id).unwrap();
    let t = target("prov-y", "node-2", "acct-9", true);

    let blob = f
        .store
        .join("blobs")
        .join(m.workspace.patch_blob.as_ref().unwrap());
    let orig = fs::read(&blob).unwrap();
    let mut perm = fs::metadata(&blob).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(false);
    fs::set_permissions(&blob, perm).unwrap();
    let mut bad = orig.clone();
    bad.extend_from_slice(b"\n+tampered\n");
    fs::write(&blob, &bad).unwrap();
    let d1 = f.root.join("t1");
    let e = run_restore(&f, &id, &d1, &t, &f.repo_a).unwrap_err();
    assert!(e.contains("hash không khớp"), "{e}");
    assert!(!d1.exists());
    fs::write(&blob, &orig).unwrap();
    assert!(
        run_restore(&f, &id, &f.root.join("t1b"), &t, &f.repo_a).is_ok(),
        "khôi phục blob gốc phải chạy lại được"
    );

    let mp = f.store.join("checkpoints").join(format!("{id}.json"));
    let morig = fs::read(&mp).unwrap();
    let mut perm = fs::metadata(&mp).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(false);
    fs::set_permissions(&mp, perm).unwrap();
    fs::write(
        &mp,
        String::from_utf8(morig.clone())
            .unwrap()
            .replace("Làm cho", "Phá"),
    )
    .unwrap();
    let d2 = f.root.join("t2");
    let e = run_restore(&f, &id, &d2, &t, &f.repo_a).unwrap_err();
    assert!(e.contains("manifest bị sửa"), "{e}");
    assert!(!d2.exists());
}

// ---- Restore thất bại khi thiếu commit (nguồn không có code revision) hoặc dest không rỗng
#[test]
fn restore_fails_closed_when_revision_unavailable_or_dest_dirty() {
    let f = fixture();
    let (id, _) = run_checkpoint(&f, &spec(&f, "prov-x", "node-1", "acct-1", true));
    let other = f.root.join("unrelated");
    fs::create_dir(&other).unwrap();
    g(&other, &["init", "--quiet", "-b", "main"]);
    fs::write(other.join("x"), "x").unwrap();
    g(&other, &["add", "-A"]);
    g(&other, &["commit", "--quiet", "-m", "x"]);
    let t = target("prov-y", "node-2", "acct-9", true);
    let d = f.root.join("nodeb");
    assert!(run_restore(&f, &id, &d, &t, &other).is_err());
    assert!(!d.exists(), "không để workspace dở dang");
    let dirty = f.root.join("dirty");
    fs::create_dir(&dirty).unwrap();
    fs::write(dirty.join("keep"), "x").unwrap();
    assert!(run_restore(&f, &id, &dirty, &t, &f.repo_a).is_err());
    assert_eq!(fs::read_to_string(dirty.join("keep")).unwrap(), "x");
}

// ---- Bất biến + idempotent + ghi atomic
#[test]
fn checkpoint_is_immutable_and_idempotent() {
    let f = fixture();
    let s = spec(&f, "prov-x", "node-1", "acct-1", true);
    let (id1, _) = run_checkpoint(&f, &s);
    let (id2, _) = run_checkpoint(&f, &s);
    assert_eq!(id1, id2, "cùng nội dung phải cùng id");
    let p = f.store.join("checkpoints").join(format!("{id1}.json"));
    assert!(fs::metadata(&p).unwrap().permissions().readonly());
    let n = fs::read_dir(f.store.join("checkpoints")).unwrap().count();
    assert_eq!(n, 1);
    // tmp không để lại file sau khi ghi
    assert_eq!(fs::read_dir(f.store.join("tmp")).unwrap().count(), 0);
    // ghi đè id đã có bằng nội dung khác bị từ chối
    let store = Store::new(&f.store).unwrap();
    let h = store.put_blob(b"abc").unwrap();
    assert!(
        fs::write(f.store.join("blobs").join(&h), b"zzz").is_err(),
        "file 0444 không ghi đè được"
    );
}

// ---- Redaction: secret giả không xuất hiện ở bất kỳ byte nào trong store
#[test]
fn fake_secret_never_reaches_store() {
    let f = fixture();
    // test in secret giả ra output, và objective/decisions cũng chứa
    fs::write(
        f.repo_a.join("check.sh"),
        format!("echo API_TOKEN={FAKE}; echo leaked {FAKE}; exit 1\n"),
    )
    .unwrap();
    g(&f.repo_a, &["add", "-A"]);
    g(&f.repo_a, &["commit", "--quiet", "-m", "noisy check"]);
    let mut s = spec(&f, "prov-x", "node-1", "acct-1", true);
    s.objective = format!("goal có secret password={FAKE}");
    s.decisions = vec![format!("đã dùng {FAKE}")];
    let (id, _) = run_checkpoint(&f, &s);
    let mut seen = 0;
    for sub in ["blobs", "checkpoints", "tmp"] {
        for e in fs::read_dir(f.store.join(sub)).unwrap() {
            let b = fs::read(e.unwrap().path()).unwrap();
            assert!(
                !b.windows(FAKE.len()).any(|w| w == FAKE.as_bytes()),
                "secret giả lọt vào store/{sub}"
            );
            seen += 1;
        }
    }
    assert!(seen >= 2);
    // đối chứng: redactor thật sự thay thế (không phải test rỗng)
    let m = Store::new(&f.store).unwrap().load_checkpoint(&id).unwrap();
    assert!(m.objective.contains("<redacted>") && m.decisions[0].contains("<redacted>"));
    assert!(!redact(&format!("x {FAKE}")).contains(FAKE));
    // secret nằm trong thay đổi chưa commit (patch) ⇒ từ chối lưu thay vì lưu lộ
    fs::write(f.repo_a.join("leak.txt"), format!("{FAKE}\n")).unwrap();
    let sp = f.root.join("spec2.json");
    fs::write(&sp, serde_json::to_vec(&s).unwrap()).unwrap();
    let o = node(&f, "a")
        .args([
            "checkpoint",
            f.repo_a.to_str().unwrap(),
            f.store.to_str().unwrap(),
            sp.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(65));
    assert!(String::from_utf8_lossy(&o.stderr).starts_with("E_SECRET_IN_WORKSPACE"));
    for e in fs::read_dir(f.store.join("blobs")).unwrap() {
        let b = fs::read(e.unwrap().path()).unwrap();
        assert!(!b.windows(FAKE.len()).any(|w| w == FAKE.as_bytes()));
    }
}

// ---- Migration schema: manifest v1 → v2 trong bộ nhớ, file gốc bất biến, id vẫn khớp bytes gốc
#[test]
fn manifest_v1_migrates_to_v2_without_rewriting() {
    let f = fixture();
    let store = Store::new(&f.store).unwrap();
    let out = store.put_blob(b"PASS").unwrap();
    let head = g(&f.repo_a, &["rev-parse", "HEAD"]);
    let v1 = serde_json::json!({
        "schema_version": 1,
        "created_by": {"node_id": "n0", "provider_id": "prov-old"},
        "task": {"id": "t-old", "version": 1},
        "objective": "goal cũ", "acceptance": ["a"], "completed": [], "remaining": ["r"], "decisions": [],
        "workspace": {"base_commit": f.base, "head_commit": head, "tree_hash": "0".repeat(40), "patch_blob": null},
        "files": [],
        "test_result": {"command": ["true"], "exit_code": 0, "output_blob": out},
        "not_transferable": ["hidden_reasoning", "provider_opaque_cache"]
    });
    let bytes = serde_json::to_vec(&v1).unwrap();
    let id = sha_hex(&bytes);
    let path = f.store.join("checkpoints").join(format!("{id}.json"));
    fs::write(&path, &bytes).unwrap();
    let m = store.load_checkpoint(&id).unwrap();
    assert_eq!(m.schema_version, 2);
    assert_eq!(m.created_by.lease_epoch, 0);
    assert!(m.task.lineage.is_empty() && m.native_session.is_none());
    assert_eq!(
        m.provider_caps,
        ProviderCaps {
            provider_id: "prov-old".into(),
            resume_supported: false
        }
    );
    assert_eq!(fs::read(&path).unwrap(), bytes, "file v1 không được ghi đè");
    // v1 không có native ref ⇒ luôn portable
    assert!(matches!(
        decide(&m, &target("prov-old", "n0", "a", true)),
        Mode::Portable(_)
    ));
    // version lạ bị từ chối
    assert!(migrate(serde_json::json!({"schema_version": 9})).is_err());
}

// ---- Exit code (ADR-0004 #7) và mã lỗi ổn định trên stderr
#[test]
fn exit_codes_and_stable_error_codes() {
    let f = fixture();
    let (id, _) = run_checkpoint(&f, &spec(&f, "prov-x", "node-1", "acct-1", true));
    let err = |o: &std::process::Output| String::from_utf8_lossy(&o.stderr).to_string();
    // 64: sai cách dùng
    let o = node(&f, "u").arg("bogus").output().unwrap();
    assert_eq!(o.status.code(), Some(64));
    assert!(err(&o).starts_with("E_USAGE"));
    let o = node(&f, "u").args(["restore", "x"]).output().unwrap();
    assert_eq!(o.status.code(), Some(64));
    // 78: thiếu store
    let t = f.root.join("t.json");
    fs::write(
        &t,
        serde_json::to_vec(&target("p", "n", "a", true)).unwrap(),
    )
    .unwrap();
    let o = node(&f, "c")
        .args(["restore", f.root.join("no-store").to_str().unwrap(), &id])
        .args([
            f.repo_a.to_str().unwrap(),
            f.root.join("d").to_str().unwrap(),
            t.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(78), "{}", err(&o));
    assert!(err(&o).starts_with("E_STORE_MISSING"));
    // 65: hash/schema/id sai
    let m = f.store.join("checkpoints").join(format!("{id}.json"));
    let orig = fs::read(&m).unwrap();
    let mut p = fs::metadata(&m).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    p.set_readonly(false);
    fs::set_permissions(&m, p).unwrap();
    fs::write(&m, [orig.as_slice(), b" "].concat()).unwrap();
    let e = run_restore(
        &f,
        &id,
        &f.root.join("d1"),
        &target("p", "n", "a", true),
        &f.repo_a,
    )
    .unwrap_err();
    assert!(e.starts_with("E_MANIFEST_TAMPERED"), "{e}");
    fs::write(&m, orig).unwrap();
}

// ---- Fail closed: field lạ, schema lạ, id path traversal
#[test]
fn unknown_field_unknown_schema_and_traversal_are_rejected() {
    let f = fixture();
    let (id, _) = run_checkpoint(&f, &spec(&f, "prov-x", "node-1", "acct-1", true));
    let store = Store::new(&f.store).unwrap();
    let m = store.load_checkpoint(&id).unwrap();
    // field lạ (chỗ chứa hidden reasoning) bị từ chối khi đọc
    let mut v = serde_json::to_value(&m).unwrap();
    v["hidden_reasoning_dump"] = "x".into();
    assert!(migrate(v).is_err());
    let mut v = serde_json::to_value(&m).unwrap();
    v["workspace"]["extra"] = 1.into();
    assert!(migrate(v).is_err());
    // và khi đó là file thật trong store (id đúng với bytes)
    let mut v = serde_json::to_value(&m).unwrap();
    v["note"] = "x".into();
    let bytes = serde_json::to_vec(&v).unwrap();
    let bid = sha_hex(&bytes);
    fs::write(
        f.store.join("checkpoints").join(format!("{bid}.json")),
        &bytes,
    )
    .unwrap();
    assert!(store.load_checkpoint(&bid).is_err());
    // schema_version lạ
    let mut v = serde_json::to_value(&m).unwrap();
    v["schema_version"] = 3.into();
    assert!(matches!(
        migrate(v),
        Err(Error::Data("schema_unsupported", _))
    ));
    // id không phải 64 hex: không ghép path
    for bad in [
        "../../etc/passwd",
        "../x",
        &"A".repeat(64),
        &"a".repeat(63),
        "",
    ] {
        assert!(store.load_checkpoint(bad).is_err(), "{bad}");
        assert!(store.get_blob(bad).is_err(), "{bad}");
    }
    // blob thiếu
    assert!(matches!(
        store.get_blob(&"0".repeat(64)),
        Err(Error::Data("blob_missing", _))
    ));
}

// ---- Redact ranh giới từ, secret ghép lúc chạy
#[test]
fn redaction_respects_word_boundary_and_runtime_secrets() {
    let key = format!("sk-{}", "P07FAKE0000not0a0real0key");
    let t = format!("dùng {key}; task-12345678 giữ nguyên; ANTHROPIC_API_KEY=abc");
    let r = redact(&t);
    assert!(!r.contains("P07FAKE0000") && !r.contains("=abc"));
    assert!(r.contains("task-12345678 giữ nguyên"));
    assert!(!contains_secret(&r));
}
