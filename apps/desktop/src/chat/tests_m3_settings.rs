//! M3-T23/T25 live-transport headless flows: Settings talks over the persistent connection, applies
//! only echoed daemon answers, and keeps typed conflicts safe.

use emza_protocol::{
    AccountCommand, AccountMode, AccountModel, AccountModelPage, AccountPage, AccountStatus,
    AccountSummary, AckResult, LeaderAnswer, LeaderBot, LeaderCommand, LeaderSummary, PackagePage,
    PackageState, PackageSummary, ProjectSummary, ThreadListKind,
};

use super::tests_composer::{Harness, group, summary};

fn account() -> AccountSummary {
    AccountSummary {
        id: "acct-1".into(),
        provider: "mock".into(),
        label: "work".into(),
        mode: AccountMode::Subscription,
        status: AccountStatus::Ready,
        status_checked_ms: Some(1),
        version: 3,
    }
}

fn package() -> PackageSummary {
    PackageSummary {
        id: "emza/mock-provider".into(),
        state: PackageState::Enabled,
        version: "0.0.0".into(),
        digest: "0".repeat(64),
        capabilities: vec!["provider.run".into()],
        granted: vec!["provider.run".into()],
        pending_version: None,
        failure_count: 0,
        package_type: Some("provider".into()),
        provider_name: Some("mock".into()),
        needs_account: Some(false),
    }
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

fn open_settings() -> Harness {
    let mut harness = Harness::loading();
    harness.rt.update(|s, _| {
        s.ws.project = Some("p-1".into());
        s.settings_open = true;
    });
    harness.tick();
    let accounts = harness.account_request();
    let packages = harness.package_request();
    let leader_rid = harness.leader_request();
    harness.mock.ack(
        &accounts,
        AckResult {
            accounts: Some(AccountPage {
                items: vec![account()],
                next_after: None,
            }),
            ..AckResult::default()
        },
    );
    harness.mock.ack(
        &packages,
        AckResult {
            packages: Some(PackagePage {
                items: vec![package()],
                next_after: None,
            }),
            ..AckResult::default()
        },
    );
    harness.mock.ack(
        &leader_rid,
        AckResult {
            leader: Some(LeaderAnswer {
                project_id: "p-1".into(),
                leader: Some(leader()),
            }),
            ..AckResult::default()
        },
    );
    harness.tick();
    harness
}

fn scroll_settings_down(harness: &mut Harness) {
    scroll_settings(harness, -2_000.0);
}

fn scroll_settings(harness: &mut Harness, amount: f32) {
    let rect = harness.element("settings").expect("settings screen").rect;
    harness
        .rt
        .wheel(rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0, amount);
    for _ in 0..12 {
        harness.rt.frame(super::tests_composer::FRAME);
    }
}

fn project(id: &str, title: &str) -> ProjectSummary {
    ProjectSummary {
        project_id: id.into(),
        title: title.into(),
        created_at: "2026-11-01T08:00:00Z".into(),
        last_activity_at: "2026-12-01T08:00:00Z".into(),
        group_count: 1,
    }
}

fn ready_project() -> Harness {
    let mut harness = Harness::loading_with_projects();
    let projects = harness.thread_request();
    harness.mock.ack(
        &projects,
        AckResult {
            projects: Some(vec![project("p-1", "Project One")]),
            ..AckResult::default()
        },
    );
    harness.tick();
    let groups = harness.thread_request();
    let groups_answer = AckResult {
        groups: Some(vec![group()]),
        project_id: Some("p-1".into()),
        ..AckResult::default()
    };
    harness.mock.ack(&groups, groups_answer);
    harness.tick();
    let roots = harness.thread_request();
    harness.mock.ack(
        &roots,
        AckResult {
            threads: Some(vec![summary("t-1", "Chat")]),
            list_kind: Some(ThreadListKind::Roots),
            ..AckResult::default()
        },
    );
    harness.tick();
    harness
        .rt
        .update(|s, tx| crate::workspace::nav::open_thread(s, tx, "t-1"));
    harness.tick();
    harness
}

#[test]
fn m3_composer_identity_uses_only_daemon_leader_data() {
    let mut harness = ready_project();
    let leader_rid = harness.leader_request();
    harness.mock.ack(
        &leader_rid,
        AckResult {
            leader: Some(LeaderAnswer {
                project_id: "p-1".into(),
                leader: Some(leader()),
            }),
            ..AckResult::default()
        },
    );
    harness.tick();
    let accounts = harness.account_request();
    assert!(matches!(
        harness.mock.lock().accounts.last(),
        Some(AccountCommand::List { .. })
    ));
    harness.mock.ack(
        &accounts,
        AckResult {
            accounts: Some(AccountPage {
                items: vec![account()],
                next_after: None,
            }),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert!(harness.element("composer-identity").is_some());
    assert!(harness.texts().contains("mock · work · model-a"));
    assert!(!harness.texts().contains("acct-1"));
}

#[test]
fn m3_settings_loads_account_package_and_assistant_over_live_transport() {
    let harness = open_settings();
    assert_eq!(harness.rt.state.accounts.items, vec![account()]);
    assert_eq!(harness.rt.state.accounts.packages, vec![package()]);
    assert_eq!(
        harness
            .rt
            .state
            .leader_config
            .current
            .as_ref()
            .map(|leader| leader.bot.version),
        Some(4)
    );
    for key in [
        "settings-account-acct-1",
        "settings-provider-mock",
        "settings-bot-provider-mock",
        "settings-bot-save",
    ] {
        assert!(harness.element(key).is_some(), "missing {key}");
    }
}

#[test]
fn m3_account_model_refresh_uses_live_command_and_shows_only_reported_entries() {
    let mut harness = open_settings();
    harness.click("account-models-acct-1");
    let request = harness.account_request();
    assert!(matches!(
        harness.mock.lock().accounts.last(),
        Some(AccountCommand::Models {
            account_id,
            refresh,
            limit,
            ..
        }) if account_id == "acct-1" && *refresh && *limit == Some(100)
    ));
    harness.mock.ack(
        &request,
        AckResult {
            account_models: Some(AccountModelPage {
                account_id: "acct-1".into(),
                refreshed: true,
                items: vec![AccountModel {
                    model_id: "model-a".into(),
                    source: "discovered".into(),
                    fetched_ms: 7,
                    entitlement: "unknown".into(),
                    billing_note: None,
                }],
                next_after: None,
            }),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert_eq!(harness.rt.state.accounts.models_busy, None);
    assert_eq!(
        harness
            .rt
            .state
            .accounts
            .models
            .get("acct-1")
            .map(|models| models.len()),
        Some(1)
    );
    assert!(harness.texts().contains("model-a · unknown · discovered"));
}

#[test]
fn m3_account_check_create_and_remove_use_live_commands_and_echoes() {
    let mut harness = open_settings();
    harness.click("account-check-acct-1");
    let check = harness.account_request();
    assert!(matches!(
        harness.mock.lock().accounts.last(),
        Some(AccountCommand::Check { account_id, .. }) if account_id == "acct-1"
    ));
    let mut checked = account();
    checked.status = AccountStatus::AuthRequired;
    checked.version = 4;
    harness.mock.ack(
        &check,
        AckResult {
            account: Some(checked),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert_eq!(
        harness.rt.state.accounts.items[0].status,
        AccountStatus::AuthRequired
    );
    assert!(!harness.rt.state.accounts.busy);

    harness.rt.update(|s, _| {
        s.accounts.provider.replace_text("mock");
        s.accounts.label.replace_text("ops");
    });
    scroll_settings(&mut harness, -300.0);
    harness.click("settings-account-create");
    let create = harness.account_request();
    assert!(
        matches!(
            harness.mock.lock().accounts.last(),
            Some(AccountCommand::Create { provider, label, mode, .. })
                if provider == "mock" && label == "ops" && *mode == AccountMode::Subscription
        ),
        "last account command: {:?}",
        harness.mock.lock().accounts.last()
    );
    let mut created = account();
    created.id = "acct-2".into();
    created.label = "ops".into();
    harness.mock.ack(
        &create,
        AckResult {
            account: Some(created),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert!(
        harness
            .rt
            .state
            .accounts
            .items
            .iter()
            .any(|item| item.id == "acct-2")
    );

    scroll_settings(&mut harness, 2_000.0);
    harness.click("account-remove-acct-1");
    assert_eq!(
        harness.rt.state.accounts.confirm_remove.as_deref(),
        Some("acct-1")
    );
    harness.click("account-remove-acct-1");
    let remove = harness.account_request();
    assert!(matches!(
        harness.mock.lock().accounts.last(),
        Some(AccountCommand::Remove { account_id, expected_version, .. })
            if account_id == "acct-1" && *expected_version == 4
    ));
    harness.mock.ack(
        &remove,
        AckResult {
            account_removed: Some("acct-1".into()),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert!(
        !harness
            .rt
            .state
            .accounts
            .items
            .iter()
            .any(|item| item.id == "acct-1")
    );
}

#[test]
fn m3_assistant_save_uses_cas_and_conflict_is_safe() {
    let mut harness = open_settings();
    harness.rt.update(|s, _| {
        s.leader_config.name.replace_text("Planner Two");
    });
    scroll_settings_down(&mut harness);
    harness.click("settings-bot-save");
    let save = harness.leader_request();
    assert!(matches!(
            harness.mock.lock().leaders.last(),
            Some(LeaderCommand::Set {
            project_id,
            name,
            provider,
            account_id,
            default_model,
            expected_bot_version,
            ..
        }) if project_id == "p-1"
            && name == "Planner Two"
            && provider == "mock"
            && account_id.as_deref() == Some("acct-1")
            && default_model.as_deref() == Some("model-a")
            && *expected_bot_version == Some(4)
    ));
    harness.mock.error(
        &save,
        emza_protocol::leader_error::CONFLICT,
        "raw daemon text",
    );
    harness.tick();
    assert!(!harness.rt.state.leader_config.busy);
    assert_eq!(
        harness.rt.state.leader_config.error,
        Some("error.bot.conflict")
    );
    assert_eq!(
        harness
            .rt
            .state
            .leader_config
            .current
            .as_ref()
            .map(|leader| leader.bot.name.as_str()),
        Some("Planner")
    );
}
