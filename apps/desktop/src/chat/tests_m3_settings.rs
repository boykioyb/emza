//! M3-T23/T25 live-transport headless flows: Settings talks over the persistent connection, applies
//! only echoed daemon answers, and keeps typed conflicts safe.

use emza_protocol::{
    AccountCommand, AccountMode, AccountModel, AccountModelPage, AccountPage, AccountStatus,
    AccountSummary, AckResult, LeaderAnswer, LeaderBot, LeaderCommand, LeaderSummary, PackagePage,
    PackageState, PackageSummary, ProjectSummary, ThreadCommand, ThreadListKind,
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
        login_env: None,
        login_command: None,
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

fn claude_package() -> PackageSummary {
    let mut package = package();
    package.id = "emza/claude-code".into();
    package.provider_name = Some("claude-code".into());
    package.needs_account = Some(true);
    package.login_env = Some("CLAUDE_CONFIG_DIR".into());
    package.login_command = Some("claude auth login".into());
    package
}

fn onboarding_ready() -> Harness {
    let mut harness = Harness::loading_with_projects();
    let projects = harness.thread_request();
    harness.mock.ack(
        &projects,
        AckResult {
            projects: Some(vec![]),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert_eq!(harness.rt.state.phase, crate::shell::state::Phase::Empty);
    let accounts = harness.account_request();
    let packages = harness.package_request();
    harness.mock.ack(
        &accounts,
        AckResult {
            accounts: Some(AccountPage {
                items: vec![],
                next_after: None,
            }),
            ..AckResult::default()
        },
    );
    harness.mock.ack(
        &packages,
        AckResult {
            packages: Some(PackagePage {
                items: vec![claude_package()],
                next_after: None,
            }),
            ..AckResult::default()
        },
    );
    harness.tick();
    harness
}

fn scroll_onboarding(harness: &mut Harness) {
    let rect = harness
        .element("onboarding")
        .expect("onboarding screen")
        .rect;
    harness
        .rt
        .wheel(rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0, -2_000.0);
    for _ in 0..12 {
        harness.rt.frame(super::tests_composer::FRAME);
    }
}

fn ready_onboarding_form() -> Harness {
    let mut harness = onboarding_ready();
    harness.click("onboarding-provider-claude-code");
    assert_eq!(harness.rt.state.onboarding.provider.text, "claude-code");
    harness.rt.update(|s, _| {
        s.onboarding.account_label.replace_text("work".to_owned());
    });
    harness.click("onboarding-account-create");
    assert!(matches!(
        harness.mock.lock().accounts.last(),
        Some(AccountCommand::Create { provider, label, .. })
            if provider == "claude-code" && label == "work"
    ));
    let create = harness.account_request();
    let mut created = account();
    created.provider = "claude-code".into();
    created.status = AccountStatus::AuthRequired;
    harness.mock.ack(
        &create,
        AckResult {
            account: Some(created.clone()),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert_eq!(harness.rt.state.onboarding.account, Some(created));
    let command =
        crate::shell::onboarding::login_command(&harness.rt.state).expect("login command");
    assert!(command.starts_with("CLAUDE_CONFIG_DIR="), "{command}");
    assert!(
        command.contains("/acct-1/config claude auth login"),
        "{command}"
    );
    assert!(
        harness.texts().contains("Run this command in Terminal"),
        "{}",
        harness.texts()
    );
    harness.click("onboarding-account-check");
    assert!(matches!(
        harness.mock.lock().accounts.last(),
        Some(AccountCommand::Check { account_id, .. }) if account_id == "acct-1"
    ));
    let check = harness.account_request();
    let mut checked = account();
    checked.provider = "claude-code".into();
    harness.mock.ack(
        &check,
        AckResult {
            account: Some(checked),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert!(matches!(
        harness.mock.lock().accounts.last(),
        Some(AccountCommand::Models { account_id, refresh: true, .. }) if account_id == "acct-1"
    ));
    let models = harness.account_request();
    harness.mock.ack(
        &models,
        AckResult {
            account_models: Some(AccountModelPage {
                account_id: "acct-1".into(),
                refreshed: true,
                items: vec![AccountModel {
                    model_id: "model-a".into(),
                    source: "discovered".into(),
                    fetched_ms: 1,
                    entitlement: "unknown".into(),
                    billing_note: None,
                }],
                next_after: None,
            }),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert_eq!(harness.rt.state.onboarding.model.text, "model-a");
    harness
}

#[test]
fn m3_first_run_onboarding_sign_in_is_provider_metadata_driven() {
    let harness = ready_onboarding_form();
    assert_eq!(harness.rt.state.onboarding.provider.text, "claude-code");
    assert_eq!(
        harness
            .rt
            .state
            .onboarding
            .account
            .as_ref()
            .map(|account| account.status),
        Some(AccountStatus::Ready)
    );
    assert_eq!(
        harness
            .rt
            .state
            .onboarding
            .models
            .iter()
            .map(|model| model.model_id.as_str())
            .collect::<Vec<_>>(),
        vec!["model-a"]
    );
    assert!(harness.texts().contains("model-a"));
    assert!(harness.texts().contains("entitlement stays unknown"));
}

#[test]
fn m3_first_run_onboarding_shell_quotes_profile_and_keeps_label_out_of_the_command() {
    let mut harness = onboarding_ready();
    harness.click("onboarding-provider-claude-code");
    harness.rt.update(|s, _| {
        s.onboarding
            .account_label
            .replace_text("work; EMZA_TOKEN=fixture-negative-control".to_owned());
    });
    harness.click("onboarding-account-create");
    let create = harness.account_request();
    let mut created = account();
    created.id = "acct-$(touch /tmp/emza-negative-control)".into();
    created.provider = "claude-code".into();
    created.status = AccountStatus::AuthRequired;
    harness.mock.ack(
        &create,
        AckResult {
            account: Some(created),
            ..AckResult::default()
        },
    );
    harness.tick();
    let command =
        crate::shell::onboarding::login_command(&harness.rt.state).expect("login command");
    assert!(command.starts_with("CLAUDE_CONFIG_DIR='"), "{command}");
    assert!(command.ends_with("/config' claude auth login"), "{command}");
    assert!(
        command.contains("acct-$(touch /tmp/emza-negative-control)"),
        "the opaque id is still shown inside shell quoting: {command}"
    );
    assert!(
        !command.contains("EMZA_TOKEN=fixture-negative-control"),
        "account label/credential-shaped text must not enter the command: {command}"
    );
}

#[test]
fn m3_first_run_onboarding_creates_leader_group_and_first_thread_in_order() {
    let mut harness = ready_onboarding_form();
    harness.rt.update(|s, _| {
        s.onboarding.leader_name.replace_text("Planner".to_owned());
    });
    scroll_onboarding(&mut harness);
    harness.click("onboarding-finish");
    assert!(matches!(
        harness.mock.lock().threads.last(),
        Some(ThreadCommand::ProjectCreate { title, .. }) if title == "Solo project"
    ));
    let project_rid = harness.thread_request();
    harness.mock.ack(
        &project_rid,
        AckResult {
            project: Some(project("p-new", "Solo project")),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert!(matches!(
        harness.mock.lock().leaders.last(),
        Some(LeaderCommand::Set {
            project_id,
            name,
            provider,
            account_id: Some(account_id),
            default_model: Some(model),
            ..
        }) if project_id == "p-new"
            && name == "Planner"
            && provider == "claude-code"
            && account_id == "acct-1"
            && model == "model-a"
    ));
    let leader_rid = harness.leader_request();
    let mut leader = leader();
    leader.bot.provider = "claude-code".into();
    harness.mock.ack(
        &leader_rid,
        AckResult {
            leader: Some(LeaderAnswer {
                project_id: "p-new".into(),
                leader: Some(leader),
            }),
            ..AckResult::default()
        },
    );
    harness.tick();
    let sent = harness.mock.lock().threads.clone();
    assert!(
        matches!(
            sent.last(),
            Some(ThreadCommand::GroupCreate { project_id: Some(project_id), title, .. })
                if project_id == "p-new" && !title.is_empty()
        ),
        "sent={sent:?} onboarding={:?}",
        harness.rt.state.onboarding
    );
    let group_rid = harness.thread_request();
    let mut group = group();
    group.group_id = "g-new".into();
    harness.mock.ack(
        &group_rid,
        AckResult {
            group: Some(group),
            project_id: Some("p-new".into()),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert!(matches!(
        harness.mock.lock().threads.last(),
        Some(ThreadCommand::Create { group_id, title, parent_id: None, .. })
            if group_id == "g-new" && title == "First conversation"
    ));
    let thread_rid = harness.thread_request();
    let mut thread = summary("t-new", "First conversation");
    thread.group_id = "g-new".into();
    harness.mock.ack(
        &thread_rid,
        AckResult {
            thread: Some(thread),
            ..AckResult::default()
        },
    );
    harness.tick();
    assert_eq!(harness.rt.state.phase, crate::shell::state::Phase::Ready);
    assert_eq!(harness.rt.state.ws.project.as_deref(), Some("p-new"));
    assert_eq!(harness.rt.state.ws.open_thread_id(), Some("t-new"));
}
