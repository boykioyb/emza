//! Contract 16 at the daemon: account references and the solo Leader over real SQLite, real
//! profile directories and the real mock provider process.

use super::*;
use emza_protocol::{
    AccountCommand, AccountMode, AccountResult, AccountStatus, LeaderCommand, LeaderResult,
    account_error, leader_error,
};
use std::os::unix::fs::PermissionsExt;

fn account(result: AccountResult) -> emza_protocol::AccountSummary {
    match result {
        AccountResult::One(account) => account,
        other => panic!("account expected, got {other:?}"),
    }
}

fn create(wiring: &mut Wiring, label: &str) -> emza_protocol::AccountSummary {
    account(
        wiring
            .account(
                "uid:1",
                &AccountCommand::Create {
                    request_id: "a-test".to_owned(),
                    provider: "mock".to_owned(),
                    label: label.to_owned(),
                    mode: AccountMode::Subscription,
                },
            )
            .expect("create account"),
    )
}

fn leader_state(result: LeaderResult) -> emza_protocol::LeaderAnswer {
    match result {
        LeaderResult::State(answer) => answer,
    }
}

fn get_leader(wiring: &mut Wiring) -> emza_protocol::LeaderAnswer {
    leader_state(
        wiring
            .leader(
                "uid:1",
                &LeaderCommand::Get {
                    request_id: "l-test".to_owned(),
                    project_id: emza_storage::DEFAULT_PROJECT_ID.to_owned(),
                },
            )
            .expect("leader get"),
    )
}

fn set_leader(
    wiring: &mut Wiring,
    account_id: Option<String>,
    expected: Option<u64>,
) -> Result<LeaderResult, emza_protocol::ErrorBody> {
    wiring.leader(
        "uid:1",
        &LeaderCommand::Set {
            request_id: "l-test".to_owned(),
            project_id: emza_storage::DEFAULT_PROJECT_ID.to_owned(),
            name: "Test Leader".to_owned(),
            provider: "mock".to_owned(),
            account_id,
            default_model: None,
            avatar_key: Some("leader".to_owned()),
            expected_bot_version: expected,
        },
    )
}

#[test]
fn account_create_list_check_and_remove_use_references_not_paths() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let created = create(&mut wiring, "work@example.test");
    assert!(created.id.starts_with("acct-"));
    assert_eq!(created.status, AccountStatus::Unknown);
    assert_eq!(created.version, 1);
    let profile = db.0.join("accounts").join(&created.id);
    for dir in [&profile, &profile.join("config"), &profile.join("home")] {
        assert_eq!(
            fs::metadata(dir).expect("profile dir").permissions().mode() & 0o777,
            0o700
        );
    }

    let listed = match wiring
        .account(
            "uid:1",
            &AccountCommand::List {
                request_id: "a-test".to_owned(),
                after: None,
                limit: Some(20),
            },
        )
        .expect("list")
    {
        AccountResult::Page(page) => page,
        other => panic!("page expected, got {other:?}"),
    };
    assert_eq!(listed.items.len(), 1);
    assert_eq!(listed.items[0].label, "work@example.test");
    let wire = serde_json::to_string(&listed).expect("json");
    assert!(!wire.contains(&db.0.display().to_string()), "{wire}");
    assert!(!wire.contains("profile_ref"), "{wire}");

    // The mock honestly says account reads are unsupported. That is a completed check whose safe
    // state is unknown, not a fabricated ready account.
    let checked = account(
        wiring
            .account(
                "uid:1",
                &AccountCommand::Check {
                    request_id: "a-test".to_owned(),
                    account_id: created.id.clone(),
                },
            )
            .expect("check"),
    );
    assert_eq!(checked.status, AccountStatus::Unknown);
    assert!(checked.status_checked_ms.is_some());
    assert_eq!(checked.version, 2);

    let removed = wiring
        .account(
            "uid:1",
            &AccountCommand::Remove {
                request_id: "a-test".to_owned(),
                account_id: created.id.clone(),
                expected_version: 2,
            },
        )
        .expect("remove");
    assert!(matches!(removed, AccountResult::Removed(id) if id == created.id));
    assert!(profile.exists(), "removal preserves the profile directory");
}

#[test]
fn account_remove_is_compare_and_swap_and_in_use_is_typed() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let created = create(&mut wiring, "used");
    let stale = wiring
        .account(
            "uid:1",
            &AccountCommand::Remove {
                request_id: "a-test".to_owned(),
                account_id: created.id.clone(),
                expected_version: 99,
            },
        )
        .expect_err("stale remove");
    assert_eq!(stale.code, account_error::CONFLICT);
    assert!(stale.retryable);

    set_leader(&mut wiring, Some(created.id.clone()), None).expect("leader with account");
    let used = wiring
        .account(
            "uid:1",
            &AccountCommand::Remove {
                request_id: "a-test".to_owned(),
                account_id: created.id.clone(),
                expected_version: 1,
            },
        )
        .expect_err("used remove");
    assert_eq!(used.code, account_error::IN_USE);
}

#[test]
fn unsupported_model_discovery_is_an_error_and_does_not_invent_models() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let created = create(&mut wiring, "models");
    let refused = wiring
        .account(
            "uid:1",
            &AccountCommand::Models {
                request_id: "a-test".to_owned(),
                account_id: created.id.clone(),
                refresh: true,
                after: None,
                limit: Some(20),
            },
        )
        .expect_err("mock has no model discovery");
    assert_eq!(refused.code, account_error::UNAVAILABLE);

    let stored = wiring
        .account(
            "uid:1",
            &AccountCommand::Models {
                request_id: "a-test".to_owned(),
                account_id: created.id,
                refresh: false,
                after: None,
                limit: Some(20),
            },
        )
        .expect("stored model page");
    match stored {
        AccountResult::Models(page) => {
            assert!(page.items.is_empty());
            assert!(!page.refreshed);
        }
        other => panic!("models expected, got {other:?}"),
    }
}

#[test]
fn leader_get_and_set_are_explicit_atomic_and_versioned() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let empty = get_leader(&mut wiring);
    assert_eq!(empty.project_id, emza_storage::DEFAULT_PROJECT_ID);
    assert!(empty.leader.is_none(), "explicit empty leader");

    let missing_project = wiring
        .leader(
            "uid:1",
            &LeaderCommand::Get {
                request_id: "l-test".to_owned(),
                project_id: "p-missing".to_owned(),
            },
        )
        .expect_err("missing project");
    assert_eq!(missing_project.code, leader_error::NOT_FOUND);

    let created = leader_state(set_leader(&mut wiring, None, None).expect("create leader"));
    let leader = created.leader.expect("leader");
    assert_eq!(leader.bot.name, "Test Leader");
    assert_eq!(leader.bot.version, 1);
    assert_eq!(leader.role, "leader");

    let stale = set_leader(&mut wiring, None, Some(99)).expect_err("stale edit");
    assert_eq!(stale.code, leader_error::CONFLICT);
    let edited = leader_state(set_leader(&mut wiring, None, Some(1)).expect("edit"));
    let edited = edited.leader.expect("leader");
    assert_eq!(edited.membership_id, leader.membership_id);
    assert_eq!(edited.bot.id, leader.bot.id);
    assert_eq!(edited.bot.version, 2);
}

#[test]
fn a_provider_that_needs_an_account_refuses_a_leader_without_one() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    // Force the direct-provider fail-closed shape: the mock package itself declares `account =
    // "none"` in its manifest, but this test exercises the service rule rather than that exception.
    wiring.provider_needs_account = true;
    let refused = set_leader(&mut wiring, None, None).expect_err("account is required");
    assert_eq!(refused.code, leader_error::ACCOUNT_REQUIRED);
    assert!(get_leader(&mut wiring).leader.is_none());
}
