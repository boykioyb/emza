//! Debug-only workspace for the fixture mode (`scripts/dev-desktop.sh` without a daemon, `--snap`):
//! two projects (the second empty), two groups, the cards of the first, and a root thread (`FIXTURE_THREAD`, the one whose chat is
//! the protocol fixture) with two child threads. The clock is fixed so a snap always reads the
//! same times.

use emza_protocol::{GroupSummary, ProjectSummary, RunStatus, ThreadSummary};
use jiff::Timestamp;

use super::state::{Page, Workspace};
use crate::inspector::view::FIXTURE_THREAD;

/// The project of the fixture workspace (the one on screen) and a second, empty one.
pub const FIXTURE_PROJECT: &str = "p-mau";
pub const OTHER_PROJECT: &str = "p-hai";
/// The group whose feed opens first.
pub const FIXTURE_GROUP: &str = "g-shell";
const OTHER_GROUP: &str = "g-jp";
/// Child threads of `FIXTURE_THREAD`, oldest first.
pub const FIXTURE_CHILDREN: [&str; 2] = ["t-child-1", "t-child-2"];

fn now() -> Timestamp {
    // 2026-12-01T10:00:00Z.
    Timestamp::from_second(1796119200).unwrap_or(Timestamp::UNIX_EPOCH)
}

fn thread(
    id: &str,
    group: &str,
    parent: Option<&str>,
    title: &str,
    created: &str,
    (runs, children, state): (u64, u64, Option<RunStatus>),
) -> ThreadSummary {
    ThreadSummary {
        thread_id: id.to_owned(),
        group_id: group.to_owned(),
        title: title.to_owned(),
        parent_id: parent.map(str::to_owned),
        created_at: Some(created.to_owned()),
        last_activity_at: Some(created.to_owned()),
        run_count: Some(runs),
        child_count: Some(children),
        last_run_state: state,
    }
}

impl Workspace {
    /// The fixture workspace, with the first group's feed open.
    pub fn fixture() -> Self {
        let mut ws = Self::default();
        ws.now = now;
        // Two projects, so the switcher can be tried in fixture mode: the first holds the groups
        // below, the second is empty.
        ws.set_projects(
            &[
                ProjectSummary {
                    project_id: FIXTURE_PROJECT.into(),
                    title: "Emza".into(),
                    created_at: "2026-11-01T08:00:00Z".into(),
                    last_activity_at: "2026-12-01T09:40:00Z".into(),
                    group_count: 2,
                },
                ProjectSummary {
                    project_id: OTHER_PROJECT.into(),
                    title: "Project thứ hai".into(),
                    created_at: "2026-11-20T08:00:00Z".into(),
                    last_activity_at: "2026-11-20T08:00:00Z".into(),
                    group_count: 0,
                },
            ],
            None,
        );
        ws.project_switched = false;
        ws.set_groups(&[
            GroupSummary {
                group_id: FIXTURE_GROUP.into(),
                title: "Thiết kế shell".into(),
                created_at: "2026-11-02T08:00:00Z".into(),
                last_activity_at: "2026-12-01T09:40:00Z".into(),
                thread_count: 4,
                latest_thread_title: Some("Báo cáo tuần".into()),
            },
            GroupSummary {
                group_id: OTHER_GROUP.into(),
                title: "日本語のテスト".into(),
                created_at: "2026-11-10T08:00:00Z".into(),
                last_activity_at: "2026-11-28T15:00:00Z".into(),
                thread_count: 1,
                latest_thread_title: Some("Kiểm tra tiêu đề tiếng Nhật".into()),
            },
        ]);
        // The daemon lists newest first.
        ws.apply_roots(
            FIXTURE_GROUP,
            &[
                thread(
                    "t-weekly",
                    FIXTURE_GROUP,
                    None,
                    "Báo cáo tuần",
                    "2026-12-01T09:00:00Z",
                    (4, 0, Some(RunStatus::Streaming)),
                ),
                thread(
                    FIXTURE_THREAD,
                    FIXTURE_GROUP,
                    None,
                    "Dựng khung cho workspace",
                    "2026-11-30T14:20:00Z",
                    (1, 2, Some(RunStatus::Completed)),
                ),
                thread(
                    "t-layout",
                    FIXTURE_GROUP,
                    None,
                    "Thiết kế bố cục MausBot",
                    "2026-11-27T10:05:00Z",
                    (3, 0, Some(RunStatus::Completed)),
                ),
                thread(
                    "t-connect",
                    FIXTURE_GROUP,
                    None,
                    "Khảo sát luồng kết nối",
                    "2026-11-20T08:30:00Z",
                    (2, 0, Some(RunStatus::Failed)),
                ),
            ],
            None,
            Page::Newest,
        );
        ws.apply_children(
            FIXTURE_THREAD,
            &[
                thread(
                    FIXTURE_CHILDREN[1],
                    FIXTURE_GROUP,
                    Some(FIXTURE_THREAD),
                    "Báo cáo tuần con",
                    "2026-11-30T16:00:00Z",
                    (1, 0, Some(RunStatus::Completed)),
                ),
                thread(
                    FIXTURE_CHILDREN[0],
                    FIXTURE_GROUP,
                    Some(FIXTURE_THREAD),
                    "Kiểm tra kết nối",
                    "2026-11-30T14:40:00Z",
                    (2, 0, Some(RunStatus::Completed)),
                ),
            ],
            None,
            Page::Newest,
        );
        ws.apply_roots(
            OTHER_GROUP,
            &[thread(
                "t-jp",
                OTHER_GROUP,
                None,
                "Kiểm tra tiêu đề tiếng Nhật",
                "2026-11-28T15:00:00Z",
                (1, 0, Some(RunStatus::Completed)),
            )],
            None,
            Page::Newest,
        );
        ws.open_group(FIXTURE_GROUP);
        ws
    }

    /// The project and the clock of the owner's screens: "Emza", and 14:30 on 3 December 2026 in
    /// Ho Chi Minh City.
    fn owner_base() -> Self {
        fn today() -> Timestamp {
            // 2026-12-03T07:30:00Z, 14:30 in Ho Chi Minh City.
            Timestamp::from_second(1796283000).unwrap_or(Timestamp::UNIX_EPOCH)
        }
        let mut ws = Self::default();
        ws.now = today;
        ws.set_projects(
            &[ProjectSummary {
                project_id: FIXTURE_PROJECT.into(),
                title: "Emza".into(),
                created_at: "2026-11-01T08:00:00Z".into(),
                last_activity_at: "2026-12-03T07:02:00Z".into(),
                group_count: 1,
            }],
            None,
        );
        ws.project_switched = false;
        ws
    }

    /// The owner's own screen as the mockup draws it since Lô 22 (the first screen of
    /// `docs/ui/mockups/owner-1x`, ADR-0027): the project "Emza", a group per day "03-12-2026" and a
    /// second group "123123" with nothing in it; in the day's group the root thread "13123"
    /// (`FIXTURE_THREAD`), made at 14:02 today (Ho Chi Minh City time), with no run and no child
    /// threads. The clock is that afternoon, 14:30.
    pub fn owner_screen() -> Self {
        let mut ws = Self::owner_base();
        ws.set_groups(&[
            GroupSummary {
                group_id: FIXTURE_GROUP.into(),
                title: "03-12-2026".into(),
                created_at: "2026-12-03T06:50:00Z".into(),
                last_activity_at: "2026-12-03T07:02:00Z".into(),
                thread_count: 1,
                latest_thread_title: Some("13123".into()),
            },
            GroupSummary {
                group_id: OTHER_GROUP.into(),
                title: "123123".into(),
                created_at: "2026-12-03T06:40:00Z".into(),
                last_activity_at: "2026-12-03T06:40:00Z".into(),
                thread_count: 0,
                latest_thread_title: None,
            },
        ]);
        ws.apply_roots(
            FIXTURE_GROUP,
            &[thread(
                FIXTURE_THREAD,
                FIXTURE_GROUP,
                None,
                "13123",
                "2026-12-03T07:02:00Z",
                (0, 0, None),
            )],
            None,
            Page::Newest,
        );
        ws.open_group(FIXTURE_GROUP);
        ws
    }

    /// The owner's thread as it was drawn in Lô 21, with two child threads that already exist (old data,
    /// or made by another client: the UI makes none since ADR-0027): one group "123123", and in it the
    /// root thread "03-12-2026" (`FIXTURE_THREAD`), made at 14:02 today, with no run and two child
    /// threads "13123" and "123123" that have none either. The clock is that afternoon, 14:30.
    pub fn owner_screen_with_children() -> Self {
        let mut ws = Self::owner_base();
        ws.set_groups(&[GroupSummary {
            group_id: FIXTURE_GROUP.into(),
            title: "123123".into(),
            created_at: "2026-12-03T06:50:00Z".into(),
            last_activity_at: "2026-12-03T07:02:00Z".into(),
            thread_count: 1,
            latest_thread_title: Some("03-12-2026".into()),
        }]);
        ws.apply_roots(
            FIXTURE_GROUP,
            &[thread(
                FIXTURE_THREAD,
                FIXTURE_GROUP,
                None,
                "03-12-2026",
                "2026-12-03T07:02:00Z",
                (0, 2, None),
            )],
            None,
            Page::Newest,
        );
        ws.apply_children(
            FIXTURE_THREAD,
            &[
                thread(
                    FIXTURE_CHILDREN[1],
                    FIXTURE_GROUP,
                    Some(FIXTURE_THREAD),
                    "123123",
                    "2026-12-03T07:05:00Z",
                    (0, 0, None),
                ),
                thread(
                    FIXTURE_CHILDREN[0],
                    FIXTURE_GROUP,
                    Some(FIXTURE_THREAD),
                    "13123",
                    "2026-12-03T07:04:00Z",
                    (0, 0, None),
                ),
            ],
            None,
            Page::Newest,
        );
        ws.open_group(FIXTURE_GROUP);
        ws
    }
}
