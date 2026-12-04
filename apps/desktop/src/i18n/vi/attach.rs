//! The Vietnamese catalog of attachments: cards, reasons, the composer lines (`attach.*`). The words are the ones the screens had
//! before the keys, unchanged: a key's text is the old literal, character for character.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Why "Đính kèm" or Gửi is off, or a drop took nothing (attach.reason)
    ("attach.reason.unsupported", "Runtime chưa hỗ trợ đính kèm"),
    (
        "attach.reason.unknown",
        "Chưa biết runtime có nhận đính kèm không",
    ),
    (
        "attach.reason.provider_no",
        "Provider này không nhận đính kèm",
    ),
    ("attach.reason.wait_upload", "Đang tải tệp lên"),
    ("attach.reason.fix_chips", "Xoá tệp lỗi (✕) rồi gửi"),
    (
        "attach.reason.too_many_files",
        "Quá nhiều tệp một lúc: chọn ít hơn rồi thử lại",
    ),
    (
        "attach.reason.dialog_failed",
        "Không mở được hộp thoại chọn tệp.",
    ),
    // What a red card says (attach.chip)
    ("attach.chip.too_large", "{size}, quá {max}"),
    ("attach.chip.over_max", "Quá {max}"),
    ("attach.chip.over_count", "Quá số tệp tối đa của một tin"),
    ("attach.chip.not_a_file", "Không phải tệp"),
    ("attach.chip.not_found", "Không tìm thấy tệp"),
    ("attach.chip.no_permission", "Không có quyền đọc"),
    ("attach.chip.unreadable", "Không đọc được"),
    ("attach.chip.empty_image", "Ảnh rỗng"),
    ("attach.chip.empty_file", "Tệp rỗng"),
    ("attach.chip.cancelled", "Đã huỷ"),
    ("attach.chip.link_lost", "Mất kết nối khi đang tải"),
    ("attach.chip.too_large_for_runtime", "Quá lớn"),
    ("attach.chip.bad_name", "Tên tệp không hợp lệ"),
    (
        "attach.chip.too_many_uploads",
        "Đang tải quá nhiều tệp cùng lúc",
    ),
    ("attach.chip.checksum", "Tệp bị đổi khi đang tải"),
    ("attach.chip.upload_failed", "Tải lên không thành công"),
    // The names a file is given when it has none (attach.file)
    ("attach.file.fallback_name", "tệp"),
    ("attach.file.pasted_image", "Ảnh dán {time}.png"),
    // The composer's lines and the file dialog (attach.composer, attach.dialog)
    (
        "attach.composer.provider_maybe",
        "Provider có thể không đọc được tệp đính kèm",
    ),
    ("attach.composer.cards_label", "Tệp đính kèm"),
    ("attach.composer.drop_hint", "Thả tệp để đính kèm"),
    ("attach.dialog.title", "Đính kèm tệp"),
];
