//! The English catalog of attachments: cards, reasons, the composer lines (`attach.*`).

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Why "Attach" or Send is off, or a drop took nothing (attach.reason)
    (
        "attach.reason.unsupported",
        "The runtime does not support attachments yet",
    ),
    (
        "attach.reason.unknown",
        "Not yet known whether the runtime accepts attachments",
    ),
    (
        "attach.reason.provider_no",
        "This provider does not accept attachments",
    ),
    ("attach.reason.wait_upload", "Uploading files"),
    (
        "attach.reason.fix_chips",
        "Remove the failed files (✕), then send",
    ),
    (
        "attach.reason.too_many_files",
        "Too many files at once: pick fewer and try again",
    ),
    (
        "attach.reason.dialog_failed",
        "Could not open the file picker.",
    ),
    // What a red card says (attach.chip)
    ("attach.chip.too_large", "{size}, over {max}"),
    ("attach.chip.over_max", "Over {max}"),
    (
        "attach.chip.over_count",
        "Over the maximum number of files per message",
    ),
    ("attach.chip.not_a_file", "Not a file"),
    ("attach.chip.not_found", "File not found"),
    ("attach.chip.no_permission", "No permission to read"),
    ("attach.chip.unreadable", "Could not read"),
    ("attach.chip.empty_image", "Empty image"),
    ("attach.chip.empty_file", "Empty file"),
    ("attach.chip.cancelled", "Cancelled"),
    ("attach.chip.link_lost", "Connection lost while uploading"),
    ("attach.chip.too_large_for_runtime", "Too large"),
    ("attach.chip.bad_name", "Invalid file name"),
    (
        "attach.chip.too_many_uploads",
        "Too many files uploading at once",
    ),
    ("attach.chip.checksum", "File changed while uploading"),
    ("attach.chip.upload_failed", "Upload failed"),
    // The names a file is given when it has none (attach.file)
    ("attach.file.fallback_name", "file"),
    ("attach.file.pasted_image", "Pasted image {time}.png"),
    // The composer's lines and the file dialog (attach.composer, attach.dialog)
    (
        "attach.composer.provider_maybe",
        "The provider may not be able to read attachments",
    ),
    ("attach.composer.cards_label", "Attachments"),
    ("attach.composer.drop_hint", "Drop files to attach"),
    ("attach.dialog.title", "Attach files"),
];
