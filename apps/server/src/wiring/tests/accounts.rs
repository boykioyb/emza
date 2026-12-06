//! Contract 16 at the daemon: account references and the solo Leader over real SQLite, real
//! profile directories and the real mock provider process.

use super::*;
use emza_application::ports::ThreadRepository;
use emza_application::session::SessionRepository;
use emza_protocol::{
    AccountCommand, AccountMode, AccountResult, AccountStatus, Event, LeaderCommand, LeaderResult,
    account_error, leader_error,
};
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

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
    set_leader_in(
        wiring,
        emza_storage::DEFAULT_PROJECT_ID,
        account_id,
        expected,
    )
}

fn set_leader_in(
    wiring: &mut Wiring,
    project_id: &str,
    account_id: Option<String>,
    expected: Option<u64>,
) -> Result<LeaderResult, emza_protocol::ErrorBody> {
    wiring.leader(
        "uid:1",
        &LeaderCommand::Set {
            request_id: "l-test".to_owned(),
            project_id: project_id.to_owned(),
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

    set_leader(&mut wiring, Some(created.id.clone()), Some(1)).expect("leader with account");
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
    let project_id = "p-leadertest";
    let project = emza_domain::ids::ProjectId::parse(project_id).expect("project id");
    wiring
        .repository_mut()
        .create_project(&project, "Leader Test")
        .expect("project");
    let empty = leader_state(
        wiring
            .leader(
                "uid:1",
                &LeaderCommand::Get {
                    request_id: "l-test".to_owned(),
                    project_id: project_id.to_owned(),
                },
            )
            .expect("leader get"),
    );
    assert_eq!(empty.project_id, project_id);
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

    let created =
        leader_state(set_leader_in(&mut wiring, project_id, None, None).expect("create leader"));
    let leader = created.leader.expect("leader");
    assert_eq!(leader.bot.name, "Test Leader");
    assert_eq!(leader.bot.version, 1);
    assert_eq!(leader.role, "leader");

    let stale = set_leader_in(&mut wiring, project_id, None, Some(99)).expect_err("stale edit");
    assert_eq!(stale.code, leader_error::CONFLICT);
    let edited = leader_state(set_leader_in(&mut wiring, project_id, None, Some(1)).expect("edit"));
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
    let leader = get_leader(&mut wiring).leader.expect("seed remains");
    assert_eq!(leader.bot.version, 1);
    assert_eq!(leader.bot.avatar_key.as_deref(), Some("seed"));
}

#[test]
fn the_dev_seed_leader_is_snapshotted_and_edits_do_not_rewrite_history() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let seeded = get_leader(&mut wiring).leader.expect("dev seed leader");
    assert_eq!(seeded.bot.provider, "mock");
    assert_eq!(seeded.bot.avatar_key.as_deref(), Some("seed"));

    let first_handle = start(&mut wiring);
    let first_run = first_handle.split_once(':').expect("handle").1;
    let first = wiring
        .repository()
        .run_snapshot(&emza_domain::ids::RunId::parse(first_run).expect("run id"))
        .expect("snapshot read")
        .expect("snapshot");
    assert_eq!(first.values.bot_name, "mock");
    assert_eq!(
        first.values.membership_id.as_deref(),
        Some(seeded.membership_id.as_str())
    );
    assert!(!first.values.package_id.is_empty());

    let mut events = Vec::new();
    drive_until(&mut wiring, &first_handle, &mut events, terminal);
    set_leader(&mut wiring, None, Some(1)).expect("rename through solo leader edit");
    let second_handle = wiring.start(THREAD, "after rename").expect("second run");
    let second_run = second_handle.split_once(':').expect("handle").1;
    let second = wiring
        .repository()
        .run_snapshot(&emza_domain::ids::RunId::parse(second_run).expect("run id"))
        .expect("snapshot read")
        .expect("snapshot");
    assert_eq!(second.values.bot_name, "Test Leader");
    let first_again = wiring
        .repository()
        .run_snapshot(&emza_domain::ids::RunId::parse(first_run).expect("run id"))
        .expect("snapshot read")
        .expect("snapshot");
    assert_eq!(first_again.values.bot_name, "mock", "history is immutable");
}

#[test]
fn run_start_without_a_leader_or_account_writes_nothing() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let project = emza_domain::ids::ProjectId::parse("p-noleader").expect("project id");
    let group = emza_domain::ids::GroupId::parse("g-noleader").expect("group id");
    let thread = emza_domain::ids::ThreadId::parse("t-noleader").expect("thread id");
    wiring
        .repository_mut()
        .create_project(&project, "No Leader")
        .expect("project");
    wiring
        .repository_mut()
        .create_group_in(&project, &group, "No Leader")
        .expect("group");
    wiring
        .repository_mut()
        .create_thread(&group, &thread, "No Leader")
        .expect("thread");
    let refused = wiring
        .start(thread.as_str(), "hello")
        .expect_err("no leader");
    assert_eq!(refused.code, leader_error::NO_LEADER);
    assert_eq!(wiring.pool.queue_depth(), 0, "nothing queued or written");

    wiring.create_group(GROUP, "Group").expect("default group");
    wiring
        .create_thread(GROUP, THREAD, "Thread")
        .expect("default thread");
    wiring.provider_needs_account = true;
    let refused = wiring.start(THREAD, "hello").expect_err("account required");
    assert_eq!(refused.code, leader_error::ACCOUNT_REQUIRED);
    assert_eq!(wiring.pool.queue_depth(), 0, "nothing spawned or queued");
}

#[test]
fn two_accounts_run_in_independent_provider_sessions() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let first_account = create(&mut wiring, "first@example.test");
    let second_account = create(&mut wiring, "second@example.test");
    let version = get_leader(&mut wiring)
        .leader
        .expect("seed leader")
        .bot
        .version;
    set_leader(&mut wiring, Some(first_account.id.clone()), Some(version))
        .expect("leader first account");
    wiring.create_group(GROUP, "Group").expect("group");
    wiring
        .create_thread(GROUP, "thread-account-first", "First")
        .expect("first thread");
    wiring
        .create_thread(GROUP, "thread-account-second", "Second")
        .expect("second thread");

    let first_handle = wiring
        .start("thread-account-first", "first account")
        .expect("first run");
    let version = get_leader(&mut wiring)
        .leader
        .expect("seed leader")
        .bot
        .version;
    set_leader(&mut wiring, Some(second_account.id.clone()), Some(version))
        .expect("leader second account");
    let second_handle = wiring
        .start("thread-account-second", "second account")
        .expect("second run");

    assert_eq!(wiring.pool.session_count(), 2);
    let deadline = Instant::now() + WAIT;
    let mut events = Vec::new();
    while Instant::now() < deadline {
        if let Some(envelope) = wiring.advance().expect("advance both sessions") {
            events.push(envelope);
        }
        let first_done = events
            .iter()
            .any(|envelope| envelope.run_id == first_handle && terminal(&envelope.event));
        let second_done = events
            .iter()
            .any(|envelope| envelope.run_id == second_handle && terminal(&envelope.event));
        if first_done && second_done {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        events
            .iter()
            .any(|envelope| envelope.run_id == first_handle && terminal(&envelope.event)),
        "first run did not finish: {events:?}"
    );
    assert!(
        events
            .iter()
            .any(|envelope| envelope.run_id == second_handle && terminal(&envelope.event)),
        "second run did not finish: {events:?}"
    );
}

#[test]
fn the_daemon_wide_session_cap_queues_one_and_bounds_the_waiting_fifo() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    wiring.create_group(GROUP, "Group").expect("group");
    let mut accounts = Vec::new();
    for index in 0..6 {
        accounts.push(create(&mut wiring, &format!("account{index}@example.test")));
    }
    let mut handles = Vec::new();
    for (index, account) in accounts.iter().take(4).enumerate() {
        let version = get_leader(&mut wiring)
            .leader
            .expect("seed leader")
            .bot
            .version;
        set_leader(&mut wiring, Some(account.id.clone()), Some(version)).expect("leader account");
        let thread = format!("thread-cap-{index}");
        wiring
            .create_thread(GROUP, &thread, "Cap")
            .expect("cap thread");
        handles.push(wiring.start(&thread, "cap").expect("session run"));
    }
    assert_eq!(wiring.pool.session_count(), 4);

    let version = get_leader(&mut wiring)
        .leader
        .expect("seed leader")
        .bot
        .version;
    set_leader(&mut wiring, Some(accounts[4].id.clone()), Some(version))
        .expect("leader fifth account");
    wiring
        .create_thread(GROUP, "thread-cap-fifth", "Cap")
        .expect("fifth thread");
    let fifth = wiring
        .start("thread-cap-fifth", "cap")
        .expect("fifth distinct session enters the bounded waiting queue");
    assert_eq!(wiring.pool.session_count(), 4, "waiting spawns no process");
    assert_eq!(wiring.pool.queue_depth(), 5);

    let version = get_leader(&mut wiring)
        .leader
        .expect("seed leader")
        .bot
        .version;
    set_leader(&mut wiring, Some(accounts[5].id.clone()), Some(version))
        .expect("leader sixth account");
    wiring
        .create_thread(GROUP, "thread-cap-sixth", "Cap")
        .expect("sixth thread");
    let error = wiring
        .start("thread-cap-sixth", "cap")
        .expect_err("test capacity makes the second waiting run full");
    assert_eq!(error.code, "queue_full");
    assert_eq!(
        wiring.pool.session_count(),
        4,
        "full queue spawns no process"
    );

    let deadline = Instant::now() + WAIT;
    let mut events = Vec::new();
    while Instant::now() < deadline {
        if let Some(envelope) = wiring.advance().expect("advance queue") {
            events.push(envelope);
        }
        if events
            .iter()
            .any(|envelope| envelope.run_id == fifth && terminal(&envelope.event))
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        events
            .iter()
            .any(|envelope| envelope.run_id == fifth && terminal(&envelope.event)),
        "waiting run never reached a terminal event: {events:?}"
    );
    assert!(
        events.iter().any(|envelope| envelope.run_id == fifth),
        "waiting run produced no replayable events: {events:?}"
    );
}

#[test]
fn leader_model_and_stored_native_session_are_part_of_run_placement() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    wiring.create_group(GROUP, "Group").expect("group");
    wiring
        .create_thread(GROUP, THREAD, "Thread")
        .expect("thread");
    let version = get_leader(&mut wiring)
        .leader
        .expect("seed leader")
        .bot
        .version;
    wiring
        .leader(
            "uid:1",
            &LeaderCommand::Set {
                request_id: "l-model".to_owned(),
                project_id: emza_storage::DEFAULT_PROJECT_ID.to_owned(),
                name: "Test Leader".to_owned(),
                provider: "mock".to_owned(),
                account_id: None,
                default_model: Some("model-1".to_owned()),
                avatar_key: Some("leader".to_owned()),
                expected_bot_version: Some(version),
            },
        )
        .expect("leader with model");
    let membership = get_leader(&mut wiring)
        .leader
        .expect("leader")
        .membership_id;
    let thread = emza_domain::ids::ThreadId::parse(THREAD).expect("thread id");
    wiring
        .repository_mut()
        .bind_native_session(&thread, &membership, "native-before")
        .expect("bind native session");

    let placement = wiring.run_placement(&thread).expect("placement");
    assert_eq!(placement.options.model.as_deref(), Some("model-1"));
    assert_eq!(placement.options.resume.as_deref(), Some("native-before"));

    let handle = wiring.start(THREAD, "use the model").expect("run");
    let mut events = Vec::new();
    drive_until(&mut wiring, &handle, &mut events, terminal);
    assert!(
        matches!(
            events.last().map(|envelope| &envelope.event),
            Some(Event::RunFailed { .. })
        ),
        "the mock must see and refuse the model option instead of ignoring it: {events:?}"
    );
}

#[test]
fn a_provider_that_died_between_runs_is_respawned_once_for_the_next_run() {
    let db = TestDb::new();
    let mut wiring = db.open("disconnect");
    let first_handle = start(&mut wiring);
    let first_child = wiring
        .pool
        .child_ids()
        .first()
        .copied()
        .expect("first child");
    let mut events = Vec::new();
    drive_until(&mut wiring, &first_handle, &mut events, terminal);
    assert!(
        matches!(
            events.last().map(|envelope| &envelope.event),
            Some(Event::RunFailed { .. })
        ),
        "disconnect scenario must fail the first run: {events:?}"
    );
    assert!(
        wiring.pool.child_ids().is_empty(),
        "dead provider process is still tracked"
    );

    let second_handle = wiring
        .start(THREAD, "after disconnect")
        .expect("second run");
    let second_child = wiring
        .pool
        .child_ids()
        .first()
        .copied()
        .expect("respawned child");
    assert_ne!(first_child, second_child);
    drive_until(&mut wiring, &second_handle, &mut Vec::new(), terminal);
}

#[test]
fn a_full_per_session_fifo_rejects_without_spawning_another_session() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let first = start(&mut wiring);
    let error = wiring
        .start(THREAD, "second run same session")
        .expect_err("capacity one is full");
    assert_eq!(error.code, "queue_full");
    assert_eq!(wiring.pool.session_count(), 1);
    let mut events = Vec::new();
    drive_until(&mut wiring, &first, &mut events, terminal);
}

#[test]
fn an_idle_empty_provider_session_closes_and_a_later_run_respawns_it() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    wiring.pool.set_idle_close_after(Duration::ZERO);
    let first = start(&mut wiring);
    assert_eq!(wiring.pool.session_count(), 1);
    drive_until(&mut wiring, &first, &mut Vec::new(), terminal);
    assert_eq!(wiring.pool.session_count(), 0, "idle session dropped");
    assert!(wiring.pool.child_ids().is_empty(), "provider child reaped");

    let second = wiring.start(THREAD, "after idle close").expect("restart");
    assert_eq!(wiring.pool.session_count(), 1, "next run respawns");
    drive_until(&mut wiring, &second, &mut Vec::new(), terminal);
}

#[test]
fn positive_native_resume_round_trips_through_daemon_and_mock() {
    let db = TestDb::new();
    let mut wiring = db.open("resume");
    let first = start(&mut wiring);
    drive_until(&mut wiring, &first, &mut Vec::new(), terminal);

    let thread = emza_domain::ids::ThreadId::parse(THREAD).expect("thread id");
    let leader = get_leader(&mut wiring);
    let membership = leader.leader.expect("leader").membership_id;
    assert_eq!(
        wiring
            .repository()
            .native_session(&thread, &membership)
            .expect("native session read")
            .map(|session| session.native_session),
        Some("native-0".to_owned())
    );

    let second = wiring.start(THREAD, "second turn").expect("resume run");
    drive_until(&mut wiring, &second, &mut Vec::new(), terminal);
    assert_eq!(
        wiring
            .repository()
            .native_session(&thread, &membership)
            .expect("native session reread")
            .map(|session| session.native_session),
        Some("native-1".to_owned())
    );
}

#[test]
fn session_not_found_clears_the_stale_native_binding_and_the_next_run_starts_new() {
    let db = TestDb::new();
    let mut wiring = db.open("resume");
    wiring.create_group(GROUP, "Group").expect("group");
    wiring
        .create_thread(GROUP, THREAD, "Thread")
        .expect("thread");
    let thread = emza_domain::ids::ThreadId::parse(THREAD).expect("thread id");
    let membership = get_leader(&mut wiring)
        .leader
        .expect("leader")
        .membership_id;
    wiring
        .repository_mut()
        .bind_native_session(&thread, &membership, "native-stale")
        .expect("bind stale session");

    let failed = wiring.start(THREAD, "stale resume").expect("run");
    let mut events = Vec::new();
    drive_until(&mut wiring, &failed, &mut events, terminal);
    assert!(
        events.iter().any(|envelope| matches!(
            &envelope.event,
            Event::RunFailed { error } if error.code == "session_not_found"
        )),
        "typed session_not_found failure: {events:?}"
    );
    assert_eq!(
        wiring
            .repository()
            .native_session(&thread, &membership)
            .expect("native session read"),
        None,
        "the stale binding is removed"
    );

    let fresh = wiring.start(THREAD, "new session").expect("fresh run");
    drive_until(&mut wiring, &fresh, &mut Vec::new(), terminal);
    assert_eq!(
        wiring
            .repository()
            .native_session(&thread, &membership)
            .expect("native session reread")
            .map(|session| session.native_session),
        Some("native-0".to_owned())
    );
}

#[test]
fn dropping_the_daemon_wiring_kills_provider_grandchildren() {
    let db = TestDb::new();
    let pid_file =
        std::env::temp_dir().join(format!("emza-server-grandchild-{}.pid", std::process::id()));
    let _ = std::fs::remove_file(&pid_file);
    let mut wiring = db.open_shell_descendant_fixture(&pid_file);
    wiring.create_group(GROUP, "Group").expect("group");
    wiring
        .create_thread(GROUP, THREAD, "Thread")
        .expect("thread");
    let _run = wiring
        .start(THREAD, "hold the provider")
        .expect("start fixture");

    let deadline = Instant::now() + WAIT;
    while !pid_file.exists() {
        assert!(
            Instant::now() < deadline,
            "grandchild pid file never appeared"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let pid = std::fs::read_to_string(&pid_file)
        .expect("grandchild pid")
        .trim()
        .to_owned();
    assert!(Path::new(&format!("/proc/{pid}")).exists());

    drop(wiring);

    let deadline = Instant::now() + WAIT;
    while Path::new(&format!("/proc/{pid}")).exists() {
        assert!(
            Instant::now() < deadline,
            "grandchild {pid} survived daemon wiring drop"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = std::fs::remove_file(&pid_file);
}
