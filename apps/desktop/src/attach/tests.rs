//! The attachment list without a daemon: what is offered, what turns red before a byte is read, the
//! room rule, the reader thread, what goes with a message and what comes back. The daemon side
//! (uploads, ids, the old-daemon trap) is `chat::tests_attach`.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use emza_design_system::components::AttachmentState;
use emza_protocol::AttachmentLimits;

use super::*;

static N: AtomicU32 = AtomicU32::new(0);

/// A directory of test files that goes with the test.
pub(crate) struct Dir(pub(crate) PathBuf);

impl Dir {
    pub(crate) fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "emza-attach-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        Self(dir)
    }

    pub(crate) fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, bytes).expect("write");
        path
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn limits(max_bytes: u64, max_per_message: u32) -> Support {
    Support::Limits(AttachmentLimits {
        max_bytes,
        max_per_message,
        ..Default::default()
    })
}

fn attach(support: Support) -> Attach {
    Attach {
        support,
        ..Attach::default()
    }
}

/// The states of the chips, in order.
fn states(attach: &Attach) -> Vec<AttachmentState> {
    attach
        .chips(Some(true))
        .into_iter()
        .map(|(_, chip)| chip.state)
        .collect()
}

fn wait_reads(attach: &mut Attach) {
    let start = Instant::now();
    while attach
        .items
        .iter()
        .any(|item| matches!(item.stage, Stage::Reading(_)))
    {
        attach.poll();
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "a read never ended"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn sizes_are_said_in_binary_units_and_the_size_over_a_limit_rounds_up() {
    assert_eq!(size_text(0), "0 B");
    assert_eq!(size_text(512), "512 B");
    assert_eq!(size_text(340 * 1024), "340 KB");
    assert_eq!(size_text(MIB + MIB / 5), "1,2 MB");
    assert_eq!(size_text(20 * MIB), "20 MB");
    // One byte over the limit must not read as the limit.
    assert_eq!(too_large(20 * MIB + 1, 20 * MIB), "20,1 MB, quá 20 MB");
    assert_eq!(too_large(25 * MIB, 20 * MIB), "25 MB, quá 20 MB");
    assert_eq!(too_large(1025, 1000), "2 KB, quá 1000 B");
}

#[test]
fn nothing_is_taken_until_the_daemon_said_what_it_takes() {
    let dir = Dir::new();
    let path = dir.file("a.txt", b"hello");
    for (support, reason) in [
        (Support::Unknown, UNKNOWN),
        (Support::Unsupported, UNSUPPORTED),
    ] {
        let mut list = attach(support);
        assert_eq!(list.add_paths(vec![path.clone()]), Err(reason));
        assert_eq!(
            list.add_image("x.png".to_owned(), Arc::from(&b"png"[..])),
            Err(reason)
        );
        assert!(list.is_empty(), "no chip, so nothing to send an id for");
        assert!(!list.busy());
    }
    assert_eq!(Support::Unknown.reason_off(), Some(UNKNOWN));
    assert_eq!(Support::Unsupported.reason_off(), Some(UNSUPPORTED));
    assert_eq!(limits(1, 1).reason_off(), None);
}

#[test]
fn a_file_over_the_limit_is_red_at_once_and_is_never_read() {
    let dir = Dir::new();
    let mut list = attach(limits(100, 10));
    list.add_paths(vec![dir.file("big.bin", &[7; 200])])
        .unwrap();
    assert!(
        !list.busy(),
        "no reader was started for a file that cannot go"
    );
    let [AttachmentState::TooLarge { detail }] = &states(&list)[..] else {
        panic!("one red chip: {:?}", states(&list));
    };
    assert_eq!(detail, "200 B, quá 100 B");
    assert!(!list.send_ready());
    assert_eq!(list.reason_waiting(), Some(FIX_CHIPS));
    assert!(list.ids().is_empty());
}

#[test]
fn an_empty_file_and_a_file_that_is_not_there_are_red_with_their_reason() {
    let dir = Dir::new();
    let mut list = attach(limits(1000, 10));
    list.add_paths(vec![
        dir.file("empty.txt", b""),
        dir.0.join("gone.txt"),
        dir.0.clone(),
    ])
    .unwrap();
    let reasons: Vec<String> = states(&list)
        .into_iter()
        .map(|state| match state {
            AttachmentState::Error { reason } => reason,
            other => panic!("red, not {other:?}"),
        })
        .collect();
    assert_eq!(
        reasons,
        ["Tệp rỗng", "Không tìm thấy tệp", "Không phải tệp"]
    );
    assert!(!list.busy());
}

#[test]
fn files_past_the_most_per_message_are_red_and_go_on_when_a_chip_leaves() {
    let dir = Dir::new();
    let mut list = attach(limits(1000, 2));
    list.add_paths(vec![
        dir.file("a.txt", b"a"),
        dir.file("b.txt", b"b"),
        dir.file("c.txt", b"c"),
    ])
    .unwrap();
    wait_reads(&mut list);
    assert!(matches!(
        states(&list)[..],
        [
            AttachmentState::Uploading { .. },
            AttachmentState::Uploading { .. },
            AttachmentState::TooLarge { .. }
        ]
    ));
    let first = list.chips(Some(true))[0].0;
    list.remove(first);
    // Room again: the third file, which was waiting, goes on and is read.
    assert!(list.busy(), "the waiting file started reading");
    wait_reads(&mut list);
    assert_eq!(list.len(), 2);
    assert!(
        states(&list)
            .iter()
            .all(|state| matches!(state, AttachmentState::Uploading { .. })),
        "{:?}",
        states(&list)
    );
}

#[test]
fn a_good_file_is_read_on_a_thread_and_then_goes_up() {
    let dir = Dir::new();
    let mut list = attach(limits(1000, 10));
    list.add_paths(vec![dir.file("notes.md", b"# hello")])
        .unwrap();
    assert!(list.busy());
    assert!(matches!(list.items[0].stage, Stage::Reading(_)));
    assert_eq!(list.reason_waiting(), Some(WAIT_UPLOAD));
    wait_reads(&mut list);
    assert!(matches!(list.items[0].stage, Stage::Uploading(_)));
    assert_eq!(list.items[0].size, 7);
    assert!(list.busy(), "an upload going up keeps the poll coming");
    assert!(!list.send_ready(), "Gửi waits until every chip is stored");
}

#[test]
fn a_pasted_image_goes_up_at_once_under_its_own_name() {
    let mut list = attach(limits(1000, 10));
    list.add_image(
        "Ảnh dán 14.02.31.png".to_owned(),
        Arc::from(&b"\x89PNG"[..]),
    )
    .unwrap();
    assert!(matches!(list.items[0].stage, Stage::Uploading(_)));
    assert_eq!(list.chips(None)[0].1.name, "Ảnh dán 14.02.31.png");
    // Over the limit: red, nothing was made of it.
    let mut small = attach(limits(2, 10));
    small
        .add_image("x.png".to_owned(), Arc::from(&b"\x89PNG"[..]))
        .unwrap();
    assert!(matches!(small.items[0].stage, Stage::TooLarge(_)));
}

fn done(id: &str, name: &str, path: &Path, size: u64) -> SentFile {
    SentFile {
        name: name.to_owned(),
        size,
        id: Some(id.to_owned()),
        source: Some(Source::Path(path.to_path_buf())),
    }
}

#[test]
fn stored_files_go_with_the_message_in_chip_order_and_leave_the_composer() {
    let dir = Dir::new();
    let path = dir.file("a.txt", b"a");
    let mut list = attach(limits(1000, 10));
    list.restore(
        vec![
            done("att_1", "a.txt", &path, 1),
            done("att_2", "b.txt", &path, 1),
        ],
        true,
    );
    assert_eq!(list.ids(), ["att_1", "att_2"]);
    assert!(list.send_ready());
    assert_eq!(list.reason_waiting(), None);
    assert!(!list.busy());
    let sent = list.take_for_send();
    assert_eq!(
        sent.iter()
            .map(|file| file.id.as_deref())
            .collect::<Vec<_>>(),
        [Some("att_1"), Some("att_2")]
    );
    assert!(list.is_empty() && list.ids().is_empty());
}

#[test]
fn a_chip_that_is_not_stored_is_not_taken_and_keeps_gửi_waiting() {
    let dir = Dir::new();
    let path = dir.file("a.txt", b"a");
    let mut list = attach(limits(100, 10));
    list.restore(vec![done("att_1", "a.txt", &path, 1)], true);
    list.add_paths(vec![dir.file("big.bin", &[1; 500])])
        .unwrap();
    assert!(!list.send_ready());
    assert_eq!(list.ids(), ["att_1"]);
    assert_eq!(list.take_for_send().len(), 1);
    assert_eq!(list.len(), 1, "the red chip stays where it is");
}

#[test]
fn files_come_back_stored_for_a_refused_start_and_upload_again_for_a_retry() {
    let dir = Dir::new();
    let path = dir.file("a.txt", b"hello");
    let file = || done("att_1", "a.txt", &path, 5);
    let mut list = attach(limits(1000, 10));
    // The daemon refused the start: no run exists, the ids are good.
    list.restore(vec![file()], true);
    assert_eq!(list.ids(), ["att_1"]);
    assert!(!list.busy());
    list.clear();
    // After a run started: its ids are spent, the file goes up again.
    list.restore(vec![file()], false);
    assert!(list.ids().is_empty(), "the old id is not reused");
    assert!(list.busy());
    wait_reads(&mut list);
    assert!(matches!(list.items[0].stage, Stage::Uploading(_)));
    // A history file has no source: it cannot be sent again, and is left out.
    list.clear();
    list.restore(
        vec![SentFile {
            name: "old.pdf".to_owned(),
            size: 9,
            id: None,
            source: None,
        }],
        false,
    );
    assert!(list.is_empty());
}

#[test]
fn files_that_come_back_while_the_daemon_has_not_answered_wait_and_go_when_it_has() {
    let dir = Dir::new();
    let path = dir.file("a.txt", b"a");
    let mut list = attach(Support::Unknown);
    // A stored file keeps its id, whatever the link: it is on the daemon.
    list.restore(vec![done("att_1", "a.txt", &path, 1)], true);
    assert_eq!(list.ids(), ["att_1"]);
    list.clear();
    // One that must go up again waits for the answer to `attachment.limits`.
    list.restore(vec![done("att_1", "a.txt", &path, 1)], false);
    assert!(matches!(list.items[0].stage, Stage::Waiting));
    assert!(list.busy() && !list.send_ready());
    assert!(
        !list.poll(),
        "nothing starts while the daemon has not answered"
    );
    list.support = limits(1000, 10);
    assert!(list.poll());
    assert!(matches!(list.items[0].stage, Stage::Reading(_)));
}

#[test]
fn a_stored_file_is_a_plain_card_and_the_provider_line_is_owed_once_while_it_never_said() {
    let dir = Dir::new();
    let path = dir.file("a.txt", b"a");
    let mut list = attach(limits(1000, 10));
    list.restore(vec![done("att_1", "a.txt", &path, 1)], true);
    let state = |provider| list.chips(provider)[0].1.state.clone();
    // Lô 18.1: the warning is no longer on the card; the composer says it once, under the cards.
    assert_eq!(state(None), AttachmentState::Ready);
    assert_eq!(state(Some(true)), AttachmentState::Ready);
    assert!(list.provider_may_not_read(None));
    assert!(
        !list.provider_may_not_read(Some(true)),
        "the provider said yes"
    );
    // A provider that said it takes none: red, it blocks the message, and no line is owed.
    assert_eq!(
        state(Some(false)),
        AttachmentState::Error {
            reason: crate::i18n::t(PROVIDER_NO).to_owned()
        }
    );
    assert!(!list.provider_may_not_read(Some(false)));
    assert!(list.chips(Some(false))[0].1.blocks_send());
    assert!(
        !list.chips(None)[0].1.blocks_send(),
        "the line does not stop the message"
    );
}

#[test]
fn the_provider_line_waits_for_a_stored_file_and_is_never_owed_for_one_that_is_not() {
    let dir = Dir::new();
    let mut list = attach(limits(100, 10));
    assert!(!list.provider_may_not_read(None), "no files, no line");
    // Going up, red or too large: nothing stored yet, so nothing to warn about.
    list.add_paths(vec![
        dir.file("a.txt", b"a"),
        dir.file("big.bin", &[7; 200]),
    ])
    .unwrap();
    assert!(!list.provider_may_not_read(None));
    let path = dir.file("b.txt", b"b");
    let mut stored = attach(limits(1000, 10));
    stored.restore(vec![done("att_1", "b.txt", &path, 1)], true);
    assert!(stored.provider_may_not_read(None));
}

#[test]
fn a_chip_names_what_it_is_and_how_far_it_has_gone() {
    let dir = Dir::new();
    let mut list = attach(limits(1000, 10));
    list.add_paths(vec![dir.file("report.pdf", b"%PDF")])
        .unwrap();
    wait_reads(&mut list);
    let chip = &list.chips(Some(true))[0].1;
    assert_eq!(chip.name, "report.pdf");
    assert_eq!(chip.size, "4 B");
    assert_eq!(chip.state, AttachmentState::Uploading { percent: 0 });
    assert!(chip.blocks_send());
    assert_eq!(chip.aria_label(), "report.pdf, 4 B, Đang tải 0%");
}

#[test]
fn clearing_the_list_hands_every_upload_still_going_to_be_cancelled() {
    let mut list = attach(limits(1000, 10));
    list.add_image("a.png".to_owned(), Arc::from(&b"\x89PNG"[..]))
        .unwrap();
    list.add_image("b.png".to_owned(), Arc::from(&b"\x89PNG"[..]))
        .unwrap();
    list.clear();
    assert!(list.is_empty());
    assert!(
        list.busy(),
        "two uploads are owed a cancel and their replies"
    );
    assert_eq!(list.orphans.len(), 2);
}

#[test]
fn media_types_are_a_hint_by_extension() {
    assert_eq!(media_type("a.PNG"), Some("image/png"));
    assert_eq!(media_type("notes.md"), Some("text/markdown"));
    assert_eq!(media_type("archive.tar.zip"), Some("application/zip"));
    assert_eq!(media_type("noext"), None);
    assert_eq!(media_type("a.unknownext"), None);
}

#[test]
fn a_drop_of_a_whole_folder_is_refused_not_cut() {
    let dir = Dir::new();
    let mut list = attach(limits(1000, 10));
    let paths: Vec<PathBuf> = (0..=MAX_CHIPS)
        .map(|i| dir.file(&format!("f{i}.txt"), b"x"))
        .collect();
    assert_eq!(list.add_paths(paths), Err(TOO_MANY_FILES));
    assert!(list.is_empty(), "nothing was taken: it is not cut to fit");
    // Up to the cap it goes (the most per message turns the rest red, nothing is read for them).
    let paths: Vec<PathBuf> = (0..MAX_CHIPS)
        .map(|i| dir.file(&format!("g{i}.txt"), b"x"))
        .collect();
    assert_eq!(list.add_paths(paths), Ok(()));
    assert_eq!(list.len(), MAX_CHIPS);
    assert_eq!(
        list.add_image("x.png".to_owned(), Arc::from(&b"\x89PNG"[..])),
        Err(TOO_MANY_FILES)
    );
}
