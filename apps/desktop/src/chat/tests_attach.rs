//! Lô 18 (contract 12): attachments in the composers, headless over a mock daemon that answers
//! the way the real one does (limits, begin/chunk/finish/cancel, the echo of `run.start`). What is
//! asserted here is what a person sees (chips, the paperclip, Gửi and why it waits, the message's
//! chips) and what the daemon is sent (never an id before it said it takes them, ids in chip order,
//! the bytes it stored are the file's).

use std::collections::BTreeMap;
use std::path::PathBuf;

use emza_protocol::{
    AckResult, AttachmentLimits, AttachmentSummary, Command, ThreadCommand, UploadTicket,
    decode_chunk, sha256_hex,
};
use rune::{ClipboardContent, ClipboardImage};
use serde_json::json;

use super::state::{Outgoing, RunState};
use super::tests_composer::{FRAME, Harness, Mock};
use crate::attach::tests::Dir;
use crate::attach::{PROVIDER_MAYBE, PROVIDER_NO, Support, UNKNOWN, UNSUPPORTED, WAIT_UPLOAD};
use crate::shell::state::State;

/// The daemon's side of attachments, answering what the desktop sent since it last looked.
struct Daemon {
    seen_threads: usize,
    seen_sent: usize,
    limits: AttachmentLimits,
    /// Answers every `attachment.*` as a daemon that predates them does.
    old: bool,
    uploads: BTreeMap<String, (String, u64, Vec<u8>)>,
    stored: Vec<(AttachmentSummary, Vec<u8>)>,
    /// Names of the uploads begun, in order.
    begun: Vec<String>,
    /// Ids of the uploads cancelled.
    cancelled: Vec<String>,
    /// Refuse the next `run.start` with this sentence.
    refuse_start: Option<&'static str>,
    /// Refuse the next `attachment.begin` with this sentence.
    refuse_begin: Option<&'static str>,
    /// Ids the `run.start`s carried, in order.
    started: Vec<Vec<String>>,
    runs: usize,
    /// Files stored so far, for ids that are never reused.
    made: usize,
    /// Hold the answers to chunks back (an upload that stays in progress).
    hold_chunks: bool,
}

impl Daemon {
    fn new() -> Self {
        Self {
            seen_threads: 0,
            seen_sent: 0,
            limits: AttachmentLimits::default(),
            old: false,
            uploads: BTreeMap::new(),
            stored: Vec::new(),
            begun: Vec::new(),
            cancelled: Vec::new(),
            refuse_start: None,
            refuse_begin: None,
            started: Vec::new(),
            runs: 0,
            made: 0,
            hold_chunks: false,
        }
    }

    fn serve(&mut self, mock: &Mock) {
        let (threads, sent) = {
            let inner = mock.lock();
            (
                inner.threads[self.seen_threads..].to_vec(),
                inner.sent[self.seen_sent..].to_vec(),
            )
        };
        self.seen_threads += threads.len();
        self.seen_sent += sent.len();
        for command in threads {
            self.thread(mock, command);
        }
        for command in sent {
            if let Command::RunStart {
                request_id,
                attachment_ids,
                ..
            } = command
            {
                self.start(mock, &request_id, attachment_ids);
            }
        }
    }

    fn refuse(mock: &Mock, rid: &str, message: &str) {
        mock.error(rid, "invalid_request", message);
    }

    fn thread(&mut self, mock: &Mock, command: ThreadCommand) {
        let attachment = matches!(
            command,
            ThreadCommand::AttachmentLimits { .. }
                | ThreadCommand::AttachmentBegin { .. }
                | ThreadCommand::AttachmentChunk { .. }
                | ThreadCommand::AttachmentFinish { .. }
                | ThreadCommand::AttachmentCancel { .. }
        );
        if !attachment {
            return;
        }
        let (ThreadCommand::AttachmentLimits { request_id }
        | ThreadCommand::AttachmentBegin { request_id, .. }
        | ThreadCommand::AttachmentChunk { request_id, .. }
        | ThreadCommand::AttachmentFinish { request_id, .. }
        | ThreadCommand::AttachmentCancel { request_id, .. }) = &command
        else {
            return;
        };
        let rid = request_id.clone();
        if self.old {
            return Self::refuse(mock, &rid, emza_protocol::UNKNOWN_COMMAND_TYPE);
        }
        match command {
            ThreadCommand::AttachmentLimits { .. } => mock.ack(
                &rid,
                AckResult {
                    attachment_limits: Some(self.limits),
                    ..AckResult::default()
                },
            ),
            ThreadCommand::AttachmentBegin { name, size, .. } => {
                if let Some(why) = self.refuse_begin.take() {
                    return Self::refuse(mock, &rid, why);
                }
                if size > self.limits.max_bytes {
                    return Self::refuse(mock, &rid, emza_protocol::ATTACHMENT_TOO_LARGE);
                }
                let id = format!("u-{:03}", self.begun.len() + 1);
                self.begun.push(name.clone());
                self.uploads.insert(id.clone(), (name, size, Vec::new()));
                mock.ack(
                    &rid,
                    AckResult {
                        upload: Some(UploadTicket {
                            upload_id: id,
                            chunk_bytes: self.limits.chunk_bytes,
                        }),
                        ..AckResult::default()
                    },
                );
            }
            ThreadCommand::AttachmentChunk {
                upload_id,
                offset,
                data,
                ..
            } => {
                if self.hold_chunks {
                    return;
                }
                let bytes = decode_chunk(&data).expect("canonical base64");
                match self.uploads.get_mut(&upload_id) {
                    Some((_, _, got)) if got.len() as u64 == offset => {
                        got.extend_from_slice(&bytes);
                        mock.ack(
                            &rid,
                            AckResult {
                                received: Some(got.len() as u64),
                                ..AckResult::default()
                            },
                        );
                    }
                    _ => Self::refuse(mock, &rid, "invalid upload"),
                }
            }
            ThreadCommand::AttachmentFinish {
                upload_id, sha256, ..
            } => match self.uploads.remove(&upload_id) {
                Some((name, size, got))
                    if got.len() as u64 == size && sha256_hex(&got) == sha256 =>
                {
                    self.made += 1;
                    let summary = AttachmentSummary {
                        attachment_id: format!("a-{:03}", self.made),
                        name,
                        size,
                        media_type: None,
                        sha256,
                    };
                    self.stored.push((summary.clone(), got));
                    mock.ack(
                        &rid,
                        AckResult {
                            attachment: Some(summary),
                            ..AckResult::default()
                        },
                    );
                }
                _ => Self::refuse(mock, &rid, "upload is incomplete"),
            },
            ThreadCommand::AttachmentCancel { upload_id, .. } => {
                self.uploads.remove(&upload_id);
                self.cancelled.push(upload_id);
                mock.ack(&rid, AckResult::default());
            }
            _ => {}
        }
    }

    fn start(&mut self, mock: &Mock, rid: &str, ids: Vec<String>) {
        if let Some(why) = self.refuse_start.take() {
            return Self::refuse(mock, rid, why);
        }
        let known: Vec<AttachmentSummary> = ids
            .iter()
            .filter_map(|id| {
                self.stored
                    .iter()
                    .find(|(a, _)| &a.attachment_id == id)
                    .map(|(a, _)| a.clone())
            })
            .collect();
        if known.len() != ids.len() {
            return Self::refuse(mock, rid, "invalid attachment");
        }
        // Once on a message a file is that message's: a second message cannot take it.
        self.stored.retain(|(a, _)| !ids.contains(&a.attachment_id));
        self.runs += 1;
        self.started.push(ids.clone());
        mock.ack(
            rid,
            AckResult {
                run_id: Some(format!("r-{}", self.runs)),
                attachments: (!ids.is_empty()).then_some(known),
                ..AckResult::default()
            },
        );
    }
}

/// The desktop on a thread, with a daemon that takes attachments.
struct World {
    h: Harness,
    d: Daemon,
}

impl World {
    fn ready() -> Self {
        Self::ready_with(|_| {})
    }

    /// [`World::ready`] with a daemon set up by `setup` before the desktop first asks it anything.
    fn ready_with(setup: impl FnOnce(&mut Daemon)) -> Self {
        let mut d = Daemon::new();
        setup(&mut d);
        let mut w = Self {
            h: Harness::ready(),
            d,
        };
        w.pump(6);
        w
    }

    /// One poll and one frame at a time, the daemon answering in between.
    fn pump(&mut self, frames: usize) {
        for _ in 0..frames {
            self.d.serve(&self.h.mock);
            self.h.tick();
        }
    }

    fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..800 {
            if done(self) {
                return;
            }
            self.pump(1);
        }
        panic!(
            "timed out waiting for {what}: chips {:?}",
            self.chip_states()
        );
    }

    fn state(&self) -> &State {
        &self.h.rt.state
    }

    fn chat(&self) -> &super::state::Chat {
        self.state().chat.as_ref().expect("the chat")
    }

    fn chip_states(&self) -> Vec<String> {
        self.chat()
            .attach
            .chips(None)
            .into_iter()
            .map(|(_, chip)| chip.aria_label())
            .collect()
    }

    fn stored_ids(&self) -> Vec<String> {
        self.chat().attach.ids()
    }

    fn all_stored(&self, n: usize) -> bool {
        self.chat().attach.len() == n && self.stored_ids().len() == n
    }

    /// The paperclip, then the dialog answered with `paths`.
    fn attach_files(&mut self, paths: Vec<PathBuf>) {
        self.h.click("composer-attach");
        assert!(
            self.h.rt.file_dialog().is_some() && self.h.rt.file_dialog_multiple(),
            "the paperclip opens the multi-file dialog"
        );
        self.h
            .rt
            .resolve_file_dialog_files(Some(paths))
            .expect("a dialog is open");
        self.h.rt.frame(FRAME);
        self.pump(1);
    }

    fn type_and_send(&mut self, text: &str) {
        self.h.focus();
        self.h.type_text(text);
        self.h.enter();
        self.pump(2);
    }

    fn run_starts(&self) -> Vec<(String, Vec<String>)> {
        self.h
            .mock
            .lock()
            .sent
            .iter()
            .filter_map(|command| match command {
                Command::RunStart {
                    text,
                    attachment_ids,
                    ..
                } => Some((text.clone(), attachment_ids.clone())),
                _ => None,
            })
            .collect()
    }

    fn send_button(&self) -> rune::ElementInfo {
        self.h.element("composer-send").expect("Send")
    }

    fn attach_button(&self) -> rune::ElementInfo {
        self.h.element("composer-attach").expect("Attach")
    }
}

/// A 1×1 PNG header: enough for Rune to take it as an image (it checks the signature and `IHDR`).
fn png() -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(&[0, 0, 0, 13]);
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]);
    bytes.extend_from_slice(&[0x1f, 0x15, 0xc4, 0x89]);
    bytes
}

// ── what is offered, and when ─────────────────────────────────────────────────────────────────

#[test]
fn the_paperclip_is_off_with_its_reason_until_the_daemon_has_answered_and_then_it_works() {
    let mut w = Harness::ready();
    let attach = w.element("composer-attach").expect("Attach");
    assert!(
        !attach.focusable,
        "nobody asked the daemon yet: not offered"
    );
    assert!(
        attach
            .help
            .as_deref()
            .is_some_and(|h| h.contains(crate::i18n::t(UNKNOWN))),
        "{:?}",
        attach.help
    );
    // The probe went out as soon as the link was up, once.
    let probes = |h: &Harness| {
        h.mock
            .lock()
            .threads
            .iter()
            .filter(|c| matches!(c, ThreadCommand::AttachmentLimits { .. }))
            .count()
    };
    assert_eq!(probes(&w), 1);
    w.tick();
    assert_eq!(probes(&w), 1, "never twice on one connection");
    let mut w = World {
        d: Daemon::new(),
        h: w,
    };
    w.pump(4);
    assert_eq!(
        w.state().attach,
        Support::Limits(AttachmentLimits::default())
    );
    let attach = w.attach_button();
    assert!(attach.focusable, "the daemon takes files: a Tab stop");
    assert_eq!(attach.label.as_deref(), Some("Attach"));
}

#[test]
fn a_daemon_that_predates_attachments_gets_no_file_and_no_id() {
    let mut w = World::ready_with(|d| d.old = true);
    assert_eq!(w.state().attach, Support::Unsupported);
    let attach = w.attach_button();
    assert!(!attach.focusable);
    assert!(
        attach
            .help
            .as_deref()
            .is_some_and(|h| h.contains(crate::i18n::t(UNSUPPORTED))),
        "{:?}",
        attach.help
    );
    // A paste of an image and a drop of files are refused with the reason, and make no chip.
    let dir = Dir::new();
    w.h.rt.update(|s, tx| {
        let content =
            ClipboardContent::new("").with_image(ClipboardImage::from_png(png()).expect("a png"));
        assert!(crate::attach::ui::paste(
            s,
            &crate::attach::ui::Target::Thread,
            &content,
            tx
        ));
    });
    let (x, y) = w.h.rt.find("message-list").expect("the transcript");
    w.h.rt
        .drop_files(vec![dir.file("a.txt", b"hello")], Some((x, y)));
    w.pump(3);
    assert!(
        w.chat().attach.is_empty(),
        "no chip for a daemon that cannot take it"
    );
    assert_eq!(w.chat().composer_error.as_deref(), Some(UNSUPPORTED));
    // Even a message that carries ids (here forced into the outbox) is not sent: the daemon would
    // start the run without the files, and a run cannot be undone.
    w.h.rt.update(|s, _| {
        let chat = s.chat.as_mut().expect("chat");
        chat.attach.support = Support::Limits(AttachmentLimits::default());
        chat.draft.replace_text("kèm tệp".to_owned());
        chat.attach.restore(
            vec![crate::attach::SentFile {
                name: "a.txt".to_owned(),
                size: 5,
                id: Some("a-777".to_owned()),
                source: Some(crate::attach::Source::Path(dir.0.join("a.txt"))),
            }],
            true,
        );
        // The chat believes the daemon takes files (a stale answer); the live link knows better.
        assert!(chat.submit(true, 0.0), "the chat's own rules let it go");
        assert!(matches!(
            chat.outbox.as_slice(),
            [Outgoing::Start { files, .. }] if files == &["a-777".to_owned()]
        ));
    });
    w.pump(3);
    assert!(
        w.run_starts().is_empty(),
        "no run.start left: {:?}",
        w.run_starts()
    );
    let chat = w.chat();
    assert!(matches!(chat.runs[0].state, RunState::Failed(_)));
    assert_eq!(
        chat.draft.text, "kèm tệp",
        "the words are back in the field"
    );
    assert_eq!(
        chat.attach.len(),
        1,
        "and the file is back as a chip: nothing was lost"
    );
}

// ── choosing, dropping, pasting ───────────────────────────────────────────────────────────────

#[test]
fn files_chosen_in_the_dialog_become_chips_that_go_up_and_gửi_waits_for_them() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![
        dir.file("báo-cáo.md", b"# Doanh thu\n"),
        dir.file("data.csv", b"a,b\n1,2\n"),
    ]);
    // Two chips, in the order they were chosen, still being read or going up.
    let chips = w.chat().attach.chips(None);
    assert_eq!(chips.len(), 2);
    assert_eq!(chips[0].1.name, "báo-cáo.md");
    assert_eq!(chips[1].1.name, "data.csv");
    assert!(w.h.element("attach-chip-0").is_some());
    assert!(w.h.element("attach-chip-1").is_some());
    assert!(chips.iter().all(|(_, chip)| chip.blocks_send()));
    // Gửi waits, with the reason, even with words in the field; Enter does not send either.
    w.h.focus();
    w.h.type_text("đọc giúp tôi");
    w.h.rt.frame(FRAME);
    let send = w.send_button();
    assert!(!send.focusable, "Gửi is off while a file is going up");
    assert!(
        send.help
            .as_deref()
            .is_some_and(|h| h.contains(crate::i18n::t(WAIT_UPLOAD))),
        "{:?}",
        send.help
    );
    w.h.enter();
    assert!(w.run_starts().is_empty(), "Enter does not send");
    // Once both are stored Gửi works.
    w.until("both files stored", |w| w.all_stored(2));
    w.h.rt.frame(FRAME);
    assert!(w.send_button().focusable, "every chip is stored: Gửi works");
    assert!(w.h.element("attach-chips").is_some());
}

#[test]
fn a_message_goes_with_its_files_in_chip_order_and_shows_them_as_chips() {
    let dir = Dir::new();
    let mut w = World::ready();
    let big = vec![b'x'; 70_000];
    w.attach_files(vec![
        dir.file("một.txt", b"mot"),
        dir.file("hai.bin", &big),
        dir.file("ba.md", b"ba"),
    ]);
    w.until("three files stored", |w| w.all_stored(3));
    // What the daemon stored is what was on disk (the bytes, not the path).
    let stored: Vec<(String, Vec<u8>)> =
        w.d.stored
            .iter()
            .map(|(a, bytes)| (a.name.clone(), bytes.clone()))
            .collect();
    assert_eq!(stored.len(), 3);
    for (name, bytes) in &stored {
        let on_disk = std::fs::read(dir.0.join(name)).expect("file");
        assert_eq!(&on_disk, bytes, "{name}: the daemon holds the file's bytes");
    }
    let ids = w.stored_ids();
    assert!(
        !w.send_button().focusable,
        "no words yet: Gửi waits for them"
    );
    w.type_and_send("xem ba tệp này");
    let starts = w.run_starts();
    assert_eq!(starts.len(), 1);
    assert_eq!(starts[0].0, "xem ba tệp này");
    assert_eq!(starts[0].1, ids, "the ids go in the order of the chips");
    w.pump(3);
    // The chips left the composer for the message.
    assert!(w.chat().attach.is_empty());
    assert!(w.h.element("attach-chips").is_none());
    let run = &w.chat().runs[0];
    assert_eq!(
        run.files
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        ["một.txt", "hai.bin", "ba.md"]
    );
    for i in 0..3 {
        assert!(
            w.h.element(&format!("user-file-0-{i}")).is_some(),
            "chip {i} under the message"
        );
    }
    let texts = w.h.texts();
    assert!(
        texts.contains("một.txt") && texts.contains("hai.bin"),
        "{texts}"
    );
    assert!(texts.contains("68 KB"), "the size under the name: {texts}");
    assert!(w.d.started == vec![ids], "{:?}", w.d.started);
}

#[test]
fn files_dropped_on_the_thread_and_an_image_pasted_become_chips() {
    let dir = Dir::new();
    let mut w = World::ready();
    let (x, y) = w.h.rt.find("message-list").expect("the transcript");
    w.h.rt
        .drop_files(vec![dir.file("thả.txt", b"drop")], Some((x, y)));
    w.pump(2);
    assert_eq!(w.chat().attach.len(), 1);
    // A pasted screenshot: no path, only its PNG, and no text with it.
    let image = png();
    w.h.focus();
    w.h.rt.paste_content(
        ClipboardContent::new("").with_image(ClipboardImage::from_png(image.clone()).expect("png")),
    );
    w.h.rt.frame(FRAME);
    w.until("both stored", |w| w.all_stored(2));
    let chips = w.chat().attach.chips(None);
    assert_eq!(chips[0].1.name, "thả.txt");
    assert!(
        chips[1].1.name.starts_with("Pasted image ") && chips[1].1.name.ends_with(".png"),
        "{}",
        chips[1].1.name
    );
    assert_eq!(
        w.d.stored[1].1, image,
        "the daemon holds the pasted image's bytes"
    );
    assert_eq!(w.d.stored[1].0.sha256, sha256_hex(&image));
    // Text still pastes as text, and makes no chip.
    w.h.rt.paste_content(ClipboardContent::new("chữ dán"));
    w.h.rt.frame(FRAME);
    assert!(w.h.draft().contains("chữ dán"));
    assert_eq!(w.chat().attach.len(), 2);
}

// ── red chips ─────────────────────────────────────────────────────────────────────────────────

#[test]
fn a_file_over_the_limit_or_past_the_most_per_message_is_red_before_a_byte_is_sent() {
    let dir = Dir::new();
    let mut w = World::ready_with(|d| {
        d.limits = AttachmentLimits {
            max_bytes: 100,
            max_per_message: 2,
            ..AttachmentLimits::default()
        };
    });
    w.attach_files(vec![
        dir.file("nhỏ.txt", b"ok"),
        dir.file("to.bin", &[7; 300]),
        dir.file("thừa.txt", b"extra"),
    ]);
    // The good file is read on a thread of its own, then begun: wait for that, then give any
    // wrong begin time to show.
    w.until("the small file went up", |w| w.d.begun.len() == 1);
    w.pump(8);
    let labels = w.chip_states();
    assert!(labels[1].contains("300 B, over 100 B"), "{labels:?}");
    assert!(
        labels[2].contains("Over the maximum number of files"),
        "{labels:?}"
    );
    // Nothing was begun for the red ones: only the small file went up.
    assert_eq!(
        w.d.begun,
        ["nhỏ.txt"],
        "no byte of a file that cannot go is sent"
    );
    w.h.focus();
    w.h.type_text("gửi đi");
    w.pump(1);
    let send = w.send_button();
    assert!(!send.focusable);
    assert!(
        send.help
            .as_deref()
            .is_some_and(|h| h.contains("Remove the failed files")),
        "{:?}",
        send.help
    );
    // ✕ on the too large one: the file past the most goes on, in its place.
    let remove =
        w.h.rt
            .elements()
            .into_iter()
            .find(|e| e.path.contains("attach-chip-1") && e.key.as_deref() == Some("chip-remove"))
            .expect("✕ of the red chip");
    let (x, y) = (
        remove.rect[0] + remove.rect[2] / 2.0,
        remove.rect[1] + remove.rect[3] / 2.0,
    );
    w.h.rt.pointer_move(x, y);
    w.h.rt.pointer_down(x, y);
    w.h.rt.pointer_up(x, y);
    w.pump(2);
    w.until("the two good files stored", |w| w.all_stored(2));
    assert_eq!(w.d.begun, ["nhỏ.txt", "thừa.txt"]);
}

#[test]
fn files_alone_are_not_a_message() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![dir.file("a.txt", b"a")]);
    w.until("stored", |w| w.all_stored(1));
    let send = w.send_button();
    assert!(
        !send.focusable,
        "the daemon refuses a message with no words"
    );
    assert!(
        send.help
            .as_deref()
            .is_some_and(|h| h.contains("Type a message to go with the files")),
        "{:?}",
        send.help
    );
    w.h.focus();
    w.h.enter();
    w.pump(2);
    assert!(w.run_starts().is_empty());
}

// ── what comes back ───────────────────────────────────────────────────────────────────────────

#[test]
fn a_refused_start_gives_the_words_and_the_files_back_with_the_same_ids() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    w.until("stored", |w| w.all_stored(1));
    let ids = w.stored_ids();
    w.d.refuse_start = Some("the provider cannot take attachments");
    w.type_and_send("lần một");
    w.pump(3);
    // No run exists: the text is in the field and the file is a stored chip again.
    assert_eq!(w.h.draft(), "lần một");
    assert_eq!(
        w.stored_ids(),
        ids,
        "the daemon still has it under the same id"
    );
    assert!(matches!(w.chat().runs[0].state, RunState::Failed(_)));
    assert!(
        w.chat().runs[0].files.is_empty(),
        "the failed row does not keep them"
    );
    // Gửi again sends the same ids, now accepted.
    w.h.focus();
    w.h.enter();
    w.pump(3);
    assert_eq!(w.d.started, vec![ids]);
}

#[test]
fn an_id_the_daemon_calls_invalid_is_uploaded_again_not_resent() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    w.until("stored", |w| w.all_stored(1));
    let old = w.stored_ids();
    // The file expired on the daemon.
    w.d.stored.clear();
    w.type_and_send("còn không");
    w.pump(3);
    assert_eq!(w.h.draft(), "còn không");
    w.until("uploaded again", |w| w.all_stored(1));
    assert_ne!(w.stored_ids(), old, "a new upload, a new id");
    w.h.focus();
    w.h.enter();
    w.pump(3);
    assert_eq!(w.d.started.len(), 1);
}

#[test]
fn retrying_a_message_with_files_puts_it_in_the_composer_and_uploads_the_files_again() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    w.until("stored", |w| w.all_stored(1));
    let first = w.stored_ids();
    w.type_and_send("thử đi");
    w.pump(3);
    // The run starts, then fails in a way that can be retried.
    w.h.mock.events(
        "r-1",
        &[
            super::tests_composer::capabilities(true),
            json!({"type": "run.failed", "error": {"code": "provider_error", "message": "x", "retryable": true}}),
        ],
    );
    w.pump(3);
    assert!(w.chat().runs[0].files.len() == 1);
    w.h.rt.update(|s, _| {
        let chat = s.chat.as_mut().expect("chat");
        let id = chat.runs[0].id;
        chat.retry(id, 0.0);
    });
    w.pump(2);
    // Nothing was sent by the retry itself: the text and the files are in the composer.
    assert_eq!(w.d.started.len(), 1, "no second run.start yet");
    assert_eq!(w.h.draft(), "thử đi");
    w.until("the file is stored again", |w| w.all_stored(1));
    assert_ne!(
        w.stored_ids(),
        first,
        "the first id belongs to the first message"
    );
    w.h.focus();
    w.h.enter();
    w.pump(3);
    assert_eq!(w.d.started.len(), 2);
    assert_ne!(w.d.started[1], w.d.started[0]);
}

#[test]
fn a_link_cut_during_an_upload_sends_the_file_again_when_the_daemon_is_back() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.d.hold_chunks = true;
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    w.pump(3);
    assert!(w.chat().attach.busy());
    // The link drops, the daemon forgets the half upload, and comes back.
    w.h.mock.lock().down = true;
    w.pump(6);
    assert!(
        w.chat().attach.busy() && w.chat().attach.ids().is_empty(),
        "the chip waits: its bytes are still here"
    );
    assert_eq!(w.state().attach, Support::Unknown);
    w.d.uploads.clear();
    w.d.hold_chunks = false;
    w.h.mock.lock().down = false;
    w.until("stored after the reconnect", |w| w.all_stored(1));
    assert_eq!(w.d.stored[0].1, b"aaa");
}

// ── routing ───────────────────────────────────────────────────────────────────────────────────

#[test]
fn uploads_of_a_thread_the_user_left_still_finish_and_their_replies_are_taken() {
    let dir = Dir::new();
    let mut w = World::ready();
    let big = vec![b'z'; 150_000];
    w.attach_files(vec![dir.file("lớn.bin", &big), dir.file("nhỏ.txt", b"n")]);
    // Leave the thread at once: its chat is parked with its uploads still going.
    w.h.rt
        .update(|s, _| crate::workspace::nav::pick_group(s, "general"));
    w.until("both stored while the thread is left", |w| {
        w.d.stored.len() == 2
    });
    assert_eq!(
        w.d.stored
            .iter()
            .map(|(a, _)| a.name.as_str())
            .collect::<Vec<_>>(),
        ["lớn.bin", "nhỏ.txt"]
    );
    assert_eq!(w.d.stored[0].1, big, "every byte of the large file arrived");
}

#[test]
fn the_poll_keeps_coming_while_a_file_is_going_up_and_may_rest_when_it_is_stored() {
    let dir = Dir::new();
    let mut w = World::ready();
    let busy = |w: &World| {
        w.state()
            .live
            .as_ref()
            .expect("live")
            .attach_busy(w.state())
    };
    let active = |w: &World| w.state().live.as_ref().expect("live").active(w.state());
    // The thread's history was asked for and nobody answered: answer it, so that nothing but the
    // files can keep the poll busy.
    let history =
        w.h.mock
            .lock()
            .threads
            .iter()
            .find_map(|c| match c {
                ThreadCommand::History { request_id, .. } => Some(request_id.clone()),
                _ => None,
            })
            .expect("thread.history was asked for");
    w.h.mock.ack(
        &history,
        AckResult {
            history: Some(emza_protocol::ThreadHistory::default()),
            ..AckResult::default()
        },
    );
    w.pump(3);
    assert!(!busy(&w) && !active(&w), "nothing to do: the poll may rest");
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    assert!(
        busy(&w) && active(&w),
        "a file is being read, then going up: the poll must keep coming"
    );
    w.until("stored", |w| w.all_stored(1));
    assert!(!busy(&w) && !active(&w), "stored: the poll may rest");
}

// ── what the provider said ────────────────────────────────────────────────────────────────────

/// The line under the cards (Lô 18.1), as the tree has it: its label, when it is on screen.
fn provider_note(w: &World) -> Option<String> {
    w.h.element(crate::attach::ui::PROVIDER_NOTE)
        .and_then(|e| e.label)
}

#[test]
fn the_provider_line_shows_once_under_the_cards_until_the_provider_says_it_can() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    // Still going up: nothing is stored, so there is nothing to warn about yet.
    assert_eq!(provider_note(&w), None);
    w.until("stored", |w| w.all_stored(1));
    w.h.rt.frame(FRAME);
    assert_eq!(
        provider_note(&w).as_deref(),
        Some(crate::i18n::t(PROVIDER_MAYBE))
    );
    // Not on the card: the card's accessible name is its name and its size.
    assert_eq!(w.chip_states(), ["a.txt, 3 B"]);
    // Two stored files, one line.
    w.attach_files(vec![dir.file("b.txt", b"bbb")]);
    w.until("both stored", |w| w.all_stored(2));
    w.h.rt.frame(FRAME);
    let notes =
        w.h.rt
            .elements()
            .into_iter()
            .filter(|e| e.key.as_deref() == Some(crate::attach::ui::PROVIDER_NOTE))
            .count();
    assert_eq!(notes, 1, "once per composer, not once per file");
    // A run whose provider says it takes attachments: no more line.
    w.type_and_send("hỏi");
    w.pump(2);
    w.h.mock.events(
        "r-1",
        &[json!({"type": "provider.capabilities", "interrupt": true, "steer": false, "queue": false, "resume": false, "attachments": true}),
          json!({"type": "run.completed"})],
    );
    w.pump(3);
    assert_eq!(w.chat().provider_attachments(), Some(true));
    w.attach_files(vec![dir.file("c.txt", b"ccc")]);
    w.until("stored", |w| w.all_stored(1));
    w.h.rt.frame(FRAME);
    assert_eq!(provider_note(&w), None);
}

#[test]
fn a_provider_that_says_nothing_about_attachments_is_unknown_not_a_yes() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.type_and_send("chào");
    w.pump(2);
    // Capabilities arrived, with no word about attachments (the mock's other scenarios): unknown.
    w.h.mock.events(
        "r-1",
        &[
            super::tests_composer::capabilities(true),
            json!({"type": "run.completed"}),
        ],
    );
    w.pump(3);
    assert!(w.chat().runs[0].capabilities_known);
    assert_eq!(w.chat().provider_attachments(), None);
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    w.until("stored", |w| w.all_stored(1));
    w.h.rt.frame(FRAME);
    assert_eq!(
        provider_note(&w).as_deref(),
        Some(crate::i18n::t(PROVIDER_MAYBE)),
        "unknown still says it may not be read"
    );
}

#[test]
fn a_provider_that_said_it_takes_no_attachments_blocks_them() {
    let mut w = World::ready();
    w.type_and_send("chào");
    w.pump(2);
    w.h.mock.events(
        "r-1",
        &[json!({"type": "provider.capabilities", "interrupt": true, "steer": false, "queue": false, "resume": false, "attachments": false}),
          json!({"type": "run.completed"})],
    );
    w.pump(3);
    assert_eq!(w.chat().provider_attachments(), Some(false));
    let attach = w.attach_button();
    assert!(!attach.focusable);
    assert!(
        attach
            .help
            .as_deref()
            .is_some_and(|h| h.contains(crate::i18n::t(PROVIDER_NO))),
        "{:?}",
        attach.help
    );
    // A chip that was already there (stored before the provider spoke) does not go: Gửi says why.
    let dir = Dir::new();
    w.h.rt.update(|s, _| {
        let chat = s.chat.as_mut().expect("chat");
        chat.attach.restore(
            vec![crate::attach::SentFile {
                name: "a.txt".to_owned(),
                size: 1,
                id: Some("a-900".to_owned()),
                source: Some(crate::attach::Source::Path(dir.0.join("a.txt"))),
            }],
            true,
        );
    });
    w.h.focus();
    w.h.type_text("còn gửi được không");
    w.pump(2);
    let send = w.send_button();
    assert!(!send.focusable, "the provider takes no files: Gửi is off");
    assert!(
        send.help
            .as_deref()
            .is_some_and(|h| h.contains(crate::i18n::t(PROVIDER_NO))),
        "{:?}",
        send.help
    );
    let before = w.run_starts().len();
    w.h.enter();
    w.pump(2);
    assert_eq!(w.run_starts().len(), before, "Enter sends nothing either");
}

// ── history ───────────────────────────────────────────────────────────────────────────────────

#[test]
fn the_files_of_a_run_from_history_are_chips_under_its_message_and_cannot_be_retried() {
    use emza_protocol::{RunStatus, RunSummary};
    let summary = |id: &str, files: Vec<AttachmentSummary>| RunSummary {
        run_id: id.to_owned(),
        // Interrupted: a run that can be retried, so only the files stand in the way.
        state: RunStatus::Interrupted,
        user_text: Some("xem tệp".to_owned()),
        created_at: "2026-12-01T08:00:00Z".to_owned(),
        last_seq: 0,
        duration_ms: None,
        attachments: files,
        snapshot: None,
    };
    let file = AttachmentSummary {
        attachment_id: "a-1".to_owned(),
        name: "cũ.pdf".to_owned(),
        size: 2048,
        ..Default::default()
    };
    let mut chat = super::state::Chat::live();
    chat.apply_history(
        &[
            summary("r-with", vec![file]),
            summary("r-without", Vec::new()),
        ],
        4,
    );
    let with = chat
        .runs
        .iter()
        .find(|run| run.wire_id.as_deref() == Some("r-with"))
        .expect("run with files");
    assert_eq!(with.files.len(), 1);
    assert_eq!(with.files[0].name, "cũ.pdf");
    assert!(with.files[0].source.is_none());
    assert!(
        !with.can_retry(),
        "nothing to upload again: only a name and a size are known"
    );
    let without = chat
        .runs
        .iter()
        .find(|run| run.wire_id.as_deref() == Some("r-without"))
        .expect("run without files");
    assert!(
        without.can_retry(),
        "the same run with no files can be retried: it is the files that stop it"
    );
}

#[test]
fn the_new_thread_made_by_the_feed_sends_its_first_message_with_the_files() {
    let dir = Dir::new();
    let mut w = World {
        h: Harness::on_feed(),
        d: Daemon::new(),
    };
    w.pump(4);
    let group = "general";
    w.h.rt.update(|s, tx| {
        crate::attach::ui::add_paths(
            s,
            &crate::attach::ui::Target::Feed(group.to_owned()),
            vec![dir.file("đầu.txt", b"first")],
            tx,
        );
    });
    w.until("the file is stored", |w| {
        w.state()
            .ws
            .feed(group)
            .is_some_and(|feed| feed.attach.ids().len() == 1)
    });
    let ids = w.state().ws.feed(group).expect("feed").attach.ids();
    w.h.focus();
    w.h.rt
        .update(|s, _| s.ws.feed_mut(group).draft = rune::TextEdit::new("bắt đầu với tệp"));
    w.h.rt.update(|s, tx| {
        if s.ws.submit_composer(group) {
            tx.request_poll();
        }
    });
    w.pump(2);
    // `thread.create` first (the files wait in the feed's composer), answered with the new thread.
    let create = {
        let mock = w.h.mock.lock();
        mock.threads
            .iter()
            .rev()
            .find_map(|c| match c {
                ThreadCommand::Create { request_id, .. } => Some(request_id.clone()),
                _ => None,
            })
            .expect("thread.create")
    };
    assert!(w.run_starts().is_empty(), "no run before the thread exists");
    w.h.mock.ack(
        &create,
        AckResult {
            thread: Some(emza_protocol::ThreadSummary {
                thread_id: "t-new".to_owned(),
                group_id: group.to_owned(),
                title: "bắt đầu với tệp".to_owned(),
                parent_id: None,
                created_at: Some("2026-12-03T08:00:00Z".to_owned()),
                last_activity_at: Some("2026-12-03T08:00:00Z".to_owned()),
                run_count: Some(0),
                child_count: Some(0),
                last_run_state: None,
            }),
            ..AckResult::default()
        },
    );
    w.pump(3);
    assert_eq!(
        w.run_starts(),
        vec![("bắt đầu với tệp".to_owned(), ids)],
        "the first run of the new thread carries the files"
    );
    assert!(
        w.state()
            .ws
            .feed(group)
            .is_some_and(|feed| feed.attach.is_empty()),
        "the feed's composer is empty again"
    );
}

// ── focus ─────────────────────────────────────────────────────────────────────────────────────

#[test]
fn after_dừng_the_focus_is_in_the_field_and_not_on_the_paperclip() {
    let mut w = World::ready();
    w.type_and_send("chạy lâu");
    w.h.mock.events(
        "r-1",
        &[
            super::tests_composer::capabilities(true),
            super::tests_composer::started(),
        ],
    );
    w.pump(3);
    // Dừng is the focused control (it was pressed), the paperclip is a Tab stop before it.
    w.h.click("stop-run");
    w.h.mock
        .events("r-1", &[json!({"type": "run.interrupted"})]);
    w.pump(4);
    assert!(matches!(w.chat().runs[0].state, RunState::Interrupted));
    assert!(
        w.h.composer_focused(),
        "Enter would open the file dialog if the focus had fallen to the paperclip"
    );
    assert!(w.h.rt.file_dialog().is_none());
}

// ── more of what a person does ────────────────────────────────────────────────────────────────

#[test]
fn x_on_a_chip_that_is_going_up_cancels_the_upload_and_leaves_nothing_stored() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.d.hold_chunks = true;
    w.attach_files(vec![dir.file("lớn.bin", &vec![b'q'; 100_000])]);
    // The file is read on a thread of its own: wait until the upload has really begun.
    w.until("the upload has begun on the daemon", |w| {
        w.d.begun.len() == 1
    });
    w.pump(2);
    assert!(
        w.chat().attach.busy(),
        "going up, the daemon is slow to answer"
    );
    let remove =
        w.h.rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("chip-remove") && e.path.contains("attach-chip-0"))
            .expect("✕ of the chip");
    let (x, y) = (
        remove.rect[0] + remove.rect[2] / 2.0,
        remove.rect[1] + remove.rect[3] / 2.0,
    );
    w.h.rt.pointer_move(x, y);
    w.h.rt.pointer_down(x, y);
    w.h.rt.pointer_up(x, y);
    w.pump(4);
    assert!(w.chat().attach.is_empty(), "the chip is gone");
    assert_eq!(
        w.d.cancelled.len(),
        1,
        "the daemon was told to let the upload go"
    );
    assert!(w.d.stored.is_empty());
}

#[test]
fn a_refusal_of_the_daemon_is_a_red_chip_with_its_reason_in_words() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.d.refuse_begin = Some(emza_protocol::ATTACHMENT_TOO_LARGE);
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    w.until("the refusal is a red card", |w| {
        w.chip_states()
            .iter()
            .any(|label| label.contains("Too large"))
    });
    let labels = w.chip_states();
    // The reason in words, with no "Lỗi:" in front: the card is red and says why.
    assert_eq!(labels, ["a.txt, 3 B, Too large"], "{labels:?}");
    assert!(w.chat().attach.ids().is_empty());
    assert!(!w.chat().attach.busy(), "a failed upload is not going on");
}

#[test]
fn files_pasted_are_chips_and_text_with_an_image_is_pasted_as_text() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.h.focus();
    // Files copied in the Finder: the clipboard also carries their names as text, which must not
    // land in the field.
    w.h.rt
        .paste_content(ClipboardContent::new("a.txt").with_files(vec![
            dir.file("a.txt", b"hello"),
            dir.file("b.txt", b"world"),
        ]));
    w.h.rt.frame(FRAME);
    w.pump(2);
    assert_eq!(w.chat().attach.len(), 2, "two files, two chips");
    assert!(
        w.h.draft().is_empty(),
        "their names were not pasted: {:?}",
        w.h.draft()
    );
    // Text with an image beside it (a copy from a page): it is text.
    w.h.rt.paste_content(
        ClipboardContent::new("đoạn chữ").with_image(ClipboardImage::from_png(png()).expect("png")),
    );
    w.h.rt.frame(FRAME);
    assert_eq!(w.h.draft(), "đoạn chữ");
    assert_eq!(
        w.chat().attach.len(),
        2,
        "no chip for the image that came with text"
    );
}

#[test]
fn the_feed_does_not_start_a_thread_while_a_file_is_still_going_up() {
    let dir = Dir::new();
    let mut w = World {
        h: Harness::on_feed(),
        d: Daemon::new(),
    };
    w.pump(4);
    let group = "general";
    w.h.rt.update(|s, tx| {
        crate::attach::ui::add_paths(
            s,
            &crate::attach::ui::Target::Feed(group.to_owned()),
            vec![dir.file("a.txt", b"aaa")],
            tx,
        );
        s.ws.feed_mut(group).draft = rune::TextEdit::new("chưa xong");
    });
    // Still being read: Enter in the feed's composer starts nothing.
    w.h.rt.update(|s, _| assert!(!s.ws.submit_composer(group)));
    assert!(
        !w.h.mock
            .lock()
            .threads
            .iter()
            .any(|c| matches!(c, ThreadCommand::Create { .. })),
        "no thread.create for a message whose file is not stored"
    );
    w.until("stored", |w| {
        w.state()
            .ws
            .feed(group)
            .is_some_and(|f| f.attach.ids().len() == 1)
    });
    w.h.rt
        .update(|s, _| assert!(s.ws.submit_composer(group), "stored: it goes"));
}

#[test]
fn the_chips_under_a_sent_message_have_no_remove_button() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    w.until("stored", |w| w.all_stored(1));
    w.type_and_send("đã gửi");
    w.pump(3);
    assert!(w.h.element("user-file-0-0").is_some());
    assert!(
        !w.h.rt.elements().into_iter().any(|e| {
            e.key.as_deref() == Some("chip-remove") && e.path.contains("user-files-0")
        }),
        "a message is not edited: no ✕ on its chips"
    );
}

#[test]
fn a_drag_with_files_over_the_screen_lights_the_composer_and_says_so_until_it_leaves() {
    let dir = Dir::new();
    let mut w = World::ready();
    let at = w.h.rt.find("message-list").expect("the transcript");
    w.h.rt.drag_files(vec![dir.file("a.txt", b"a")], Some(at));
    w.h.rt.frame(FRAME);
    assert!(w.chat().attach.dropping);
    assert!(
        w.h.element("attach-drop-hint").is_some(),
        "Drop files to attach"
    );
    w.h.rt.drag_files_leave();
    w.h.rt.frame(FRAME);
    assert!(!w.chat().attach.dropping);
    assert!(w.h.element("attach-drop-hint").is_none());
}

#[test]
fn when_a_run_ends_by_itself_while_dừng_has_the_focus_it_does_not_fall_to_the_paperclip() {
    let mut w = World::ready();
    w.type_and_send("chạy rồi tự xong");
    w.h.mock.events(
        "r-1",
        &[
            super::tests_composer::capabilities(true),
            super::tests_composer::started(),
        ],
    );
    w.pump(3);
    assert!(
        w.h.element("stop-run").is_some(),
        "Dừng is offered while the run goes"
    );
    // Dừng has the keyboard's focus (it was reached with Tab), and the run ends on its own.
    w.h.rt.update(|_, tx| tx.focus("stop-run", true));
    w.h.rt.frame(FRAME);
    w.h.mock.events("r-1", &[json!({"type": "run.completed"})]);
    w.pump(4);
    assert!(matches!(w.chat().runs[0].state, RunState::Completed));
    assert!(w.h.element("stop-run").is_none());
    assert!(
        !w.h.element("composer-attach").is_some_and(|e| e.focused),
        "the focus fell to the paperclip: Enter would open the file dialog"
    );
    // Enter now does not open the dialog.
    w.h.enter();
    assert!(w.h.rt.file_dialog().is_none());
}

#[test]
fn the_poll_comes_every_frame_while_a_file_goes_up_and_slows_down_after() {
    let dir = Dir::new();
    let mut w = World::ready();
    let history =
        w.h.mock
            .lock()
            .threads
            .iter()
            .find_map(|c| match c {
                ThreadCommand::History { request_id, .. } => Some(request_id.clone()),
                _ => None,
            })
            .expect("thread.history was asked for");
    w.h.mock.ack(
        &history,
        AckResult {
            history: Some(emza_protocol::ThreadHistory::default()),
            ..AckResult::default()
        },
    );
    w.pump(3);
    let wake = |w: &World| w.state().live.as_ref().expect("live").next_wake(w.state());
    assert_eq!(wake(&w), super::live::IDLE_WAKE, "nothing going on");
    w.attach_files(vec![dir.file("a.txt", b"aaa")]);
    assert_eq!(
        wake(&w),
        std::time::Duration::ZERO,
        "a file going up: every frame, or a 20 MiB file takes twice as long as measured"
    );
    w.until("stored", |w| w.all_stored(1));
    w.pump(2);
    assert_eq!(
        wake(&w),
        super::live::IDLE_WAKE,
        "stored: the poll may rest"
    );
}

#[test]
fn files_of_several_megabytes_in_three_composers_at_once_all_arrive_whole() {
    let dir = Dir::new();
    let mut w = World::ready();
    // Past one window of chunks and past the client's shared budget: refills after acks and the
    // budget handing its room on, through `Live`, for the thread shown, one left and a feed.
    let shown: Vec<u8> = (0..1_048_576u32).map(|i| (i % 251) as u8).collect();
    let left: Vec<u8> = (0..400_000u32).map(|i| (i % 241) as u8).collect();
    let feed: Vec<u8> = (0..400_000u32).map(|i| (i % 239) as u8).collect();
    w.attach_files(vec![dir.file("lớn.bin", &left)]);
    // Leave the thread: its chat (and its file) is parked.
    w.h.rt
        .update(|s, _| crate::workspace::nav::pick_group(s, "general"));
    w.h.rt.update(|s, tx| {
        crate::attach::ui::add_paths(
            s,
            &crate::attach::ui::Target::Feed("general".to_owned()),
            vec![dir.file("feed.bin", &feed)],
            tx,
        );
    });
    // And a thread on screen with its own: open it again and attach.
    w.h.rt
        .update(|s, tx| crate::workspace::nav::open_thread(s, tx, super::tests_composer::THREAD));
    w.pump(2);
    w.h.rt.update(|s, tx| {
        crate::attach::ui::add_paths(
            s,
            &crate::attach::ui::Target::Thread,
            vec![dir.file("shown.bin", &shown)],
            tx,
        );
    });
    w.until("all three stored", |w| w.d.stored.len() == 3);
    let mut bytes: Vec<(String, Vec<u8>)> =
        w.d.stored
            .iter()
            .map(|(a, b)| (a.name.clone(), b.clone()))
            .collect();
    bytes.sort();
    assert_eq!(
        bytes,
        vec![
            ("feed.bin".to_owned(), feed),
            ("lớn.bin".to_owned(), left),
            ("shown.bin".to_owned(), shown),
        ],
        "every byte of every file arrived, from three composers at once"
    );
}

#[test]
fn the_chip_shows_the_progress_of_the_upload_as_it_goes() {
    let dir = Dir::new();
    let mut w = World::ready();
    let big: Vec<u8> = (0..1_048_576u32).map(|i| (i % 251) as u8).collect();
    w.attach_files(vec![dir.file("lớn.bin", &big)]);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..800 {
        w.pump(1);
        if let Some(chip) = w.h.element("attach-chip-0")
            && let Some(label) = chip.label
            && let Some(at) = label.find("Uploading ")
            && let Ok(percent) = label[at + "Uploading ".len()..]
                .trim_end_matches('%')
                .parse::<u32>()
        {
            seen.insert(percent);
        }
        if w.all_stored(1) {
            break;
        }
    }
    assert!(w.all_stored(1));
    assert!(
        seen.iter().any(|percent| (1..100).contains(percent)),
        "the chip said {seen:?}: the view must be rebuilt while the upload moves, or it reads 0% to the end"
    );
}

#[test]
fn the_poll_says_something_changed_for_as_long_as_an_upload_goes_so_the_percent_is_redrawn() {
    let dir = Dir::new();
    let mut w = World::ready();
    let big: Vec<u8> = (0..1_048_576u32).map(|i| (i % 251) as u8).collect();
    w.attach_files(vec![dir.file("lớn.bin", &big)]);
    // Until the chip has a percent: the file is read, begun and its first window is acked.
    w.until("the upload is moving", |w| {
        w.h.element("attach-chip-0")
            .and_then(|chip| chip.label)
            .is_some_and(|label| label.contains("Uploading ") && !label.contains("Uploading 0%"))
    });
    let step = |w: &mut World| {
        let mut changed = false;
        w.h.rt.update(|s, _| {
            let mut live = s.live.take().expect("live");
            changed = live.attach_step(s);
            s.live = Some(live);
        });
        changed
    };
    assert!(
        step(&mut w),
        "the upload is going: the view must be built again or the chip's percent stands still"
    );
    w.until("stored", |w| w.all_stored(1));
    w.pump(3);
    assert!(!step(&mut w), "nothing moves any more: nothing to redraw");
}

mod cards;
