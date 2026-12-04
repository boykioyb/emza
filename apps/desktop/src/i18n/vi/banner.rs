//! The Vietnamese catalog of the connection and provider banners (`banner.*`). The words are the ones the screens had
//! before the keys, unchanged: a key's text is the old literal, character for character.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // The "Chi tiết" button of a lost connection and the line it opens
    ("banner.details", "Chi tiết"),
    (
        "banner.details.text",
        "Lịch sử đã tải vẫn có thể đọc. Gửi tin sẽ khả dụng khi runtime kết nối lại.",
    ),
];
