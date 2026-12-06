//! M3-T23/T24 headless account-settings checks: real daemon-shaped data only, no fabricated provider
//! metadata, no profile paths or credential material, and account removal is a two-step action.

use emza_protocol::{
    AccountMode, AccountStatus, AccountSummary, LeaderBot, LeaderSummary, PackageState,
    PackageSummary,
};
use rune::{ElementInfo, Env, Runtime};

use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::view;

const FRAME: f64 = 1.0 / 60.0;

fn base() -> State {
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.project = Some("test".into());
    s.connection = Some(Connection::Connected);
    s.ws = crate::workspace::state::Workspace::fixture();
    s.settings_open = true;
    s
}

fn runtime(mut state: State) -> Runtime<State> {
    state.accounts.load = crate::workspace::state::Load::Loaded;
    let mut rt = Runtime::new(state, view, (1100.0, 720.0), Env::new(true, 1.0));
    for _ in 0..12 {
        rt.frame(FRAME);
    }
    rt
}

fn live(rt: &Runtime<State>) -> Vec<ElementInfo> {
    rt.elements().into_iter().filter(|e| !e.exiting).collect()
}

fn has(rt: &Runtime<State>, key: &str) -> bool {
    live(rt).iter().any(|e| e.key.as_deref() == Some(key))
}

fn text_of(rt: &Runtime<State>) -> String {
    live(rt)
        .into_iter()
        .filter_map(|e| e.text.or(e.label))
        .collect::<Vec<_>>()
        .join("\n")
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no hit point for {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(FRAME);
}

fn account() -> AccountSummary {
    AccountSummary {
        id: "acct-1".into(),
        provider: "mock".into(),
        label: "work".into(),
        mode: AccountMode::Subscription,
        status: AccountStatus::AuthRequired,
        status_checked_ms: Some(1_700_000_000_000),
        version: 3,
    }
}

fn package() -> PackageSummary {
    PackageSummary {
        id: "emza/mock".into(),
        state: PackageState::Enabled,
        version: "0.1.0".into(),
        digest: "0".repeat(64),
        capabilities: vec!["provider.run".into()],
        granted: vec!["provider.run".into()],
        pending_version: None,
        failure_count: 0,
        package_type: Some("provider".into()),
        provider_name: Some("mock".into()),
        needs_account: Some(false),
        login_env: None,
        login_command: None,
    }
}

#[test]
fn m3_accounts_empty_state_and_create_form_are_real_controls() {
    let rt = runtime(base());
    for key in [
        "settings-accounts-section",
        "settings-accounts-summary",
        "settings-account-provider",
        "settings-account-label",
        "settings-account-create",
    ] {
        assert!(has(&rt, key), "missing {key}");
    }
    let all = text_of(&rt);
    assert!(all.contains("No accounts yet"), "{all}");
    assert!(
        !all.contains("/Users/"),
        "no absolute path may be shown: {all}"
    );
    assert!(
        !all.contains("token"),
        "no credential material may be shown: {all}"
    );
}

#[test]
fn m3_account_row_shows_reference_and_safe_status_only() {
    let mut s = base();
    s.accounts.items = vec![account()];
    let rt = runtime(s);
    assert!(has(&rt, "settings-account-acct-1"));
    assert!(has(&rt, "account-check-acct-1"));
    assert!(has(&rt, "account-remove-acct-1"));
    let all = text_of(&rt);
    assert!(all.contains("work · mock"), "{all}");
    assert!(all.contains("Sign-in required"), "{all}");
    assert!(all.contains("2023-11-14T22:13:20.000Z"), "{all}");
    assert!(!all.contains("profile"), "{all}");
    assert!(!all.contains("/Users/"), "{all}");
}

#[test]
fn m3_account_remove_needs_confirmation_before_a_wire_request() {
    let mut s = base();
    s.accounts.items = vec![account()];
    let mut rt = runtime(s);
    assert!(rt.state.accounts.confirm_remove.is_none());
    click(&mut rt, "account-remove-acct-1");
    assert_eq!(rt.state.accounts.confirm_remove.as_deref(), Some("acct-1"));
    assert!(rt.state.accounts.items.iter().any(|a| a.id == "acct-1"));
    assert!(
        !rt.state.accounts.busy,
        "no live request was sent without confirmation"
    );
}

fn leader() -> LeaderSummary {
    LeaderSummary {
        membership_id: "mem-1".into(),
        account_id: Some("acct-1".into()),
        role: "leader".into(),
        created_ms: 1,
        bot: LeaderBot {
            id: "bot-1".into(),
            name: "Planner".into(),
            provider: "mock".into(),
            default_model: Some("model-a".into()),
            avatar_key: None,
            version: 4,
        },
    }
}

#[test]
fn m3_assistant_settings_show_daemon_data_and_account_reference() {
    let mut s = base();
    s.accounts.items = vec![account()];
    s.accounts.packages = vec![package()];
    s.accounts.packages_load = crate::workspace::state::Load::Loaded;
    s.leader_config.fill(Some(leader()));
    let rt = runtime(s);
    for key in [
        "settings-bot-section",
        "settings-bot-name",
        "settings-bot-provider",
        "settings-bot-model",
        "settings-bot-account-none",
        "settings-bot-account-acct-1",
        "settings-bot-save",
        "settings-bot-provider-mock",
    ] {
        assert!(has(&rt, key), "missing {key}");
    }
    let all = text_of(&rt);
    assert!(all.contains("Planner"), "{all}");
    assert!(all.contains("work · mock · acct-1"), "{all}");
    assert!(!all.contains("/Users/"), "{all}");
    assert!(!all.contains("token"), "{all}");
}

#[test]
fn m3_assistant_settings_explicit_absence_is_not_a_fabricated_bot() {
    let mut s = base();
    s.leader_config.fill(None);
    let rt = runtime(s);
    let all = text_of(&rt);
    assert!(all.contains("No assistant configured"), "{all}");
    assert!(!all.contains("Planner"), "{all}");
    assert!(has(&rt, "settings-bot-save"));
}
