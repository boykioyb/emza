//! The Vietnamese catalog of the components: the source. The words are the ones the components had
//! before the keys, unchanged: a key's text is the old literal, character for character. Keys are
//! `ds.<component>.<what>`; a `{name}` is a hole the component fills ([`super::t_args`]).

use super::Entries;

pub(super) const COMPONENTS: Entries = &[
    // Attachment card
    ("ds.attachment.uploading", "Đang tải {percent}%"),
    ("ds.attachment.remove", "Xoá {name}"),
    // Composer frame and toolbar
    ("ds.composer.frame", "Soạn tin nhắn"),
    ("ds.composer.attach", "Đính kèm"),
    ("ds.composer.attach_soon", "Chưa có trong bản này"),
    // Connection banner
    (
        "ds.banner.reconnecting",
        "Mất kết nối runtime. Đang thử lại…",
    ),
    (
        "ds.banner.disconnected",
        "Không kết nối được runtime. Run đang chạy có thể vẫn tiếp tục.",
    ),
    ("ds.banner.runtime_down", "Runtime cục bộ chưa chạy."),
    ("ds.banner.restored", "Đã kết nối lại."),
    (
        "ds.banner.provider_error",
        "Provider {provider} gặp lỗi xác thực/quota",
    ),
    ("ds.banner.action.retry_now", "Thử ngay"),
    ("ds.banner.action.retry", "Thử lại"),
    ("ds.banner.action.start", "Khởi động"),
    ("ds.banner.action.open_settings", "Mở Settings"),
    // Message bubble
    ("ds.message.you", "Bạn"),
    // Run footer
    ("ds.run_footer.tokens_observed", "{value} token (đo được)"),
    (
        "ds.run_footer.tokens_estimated",
        "~{value} token (ước lượng)",
    ),
    ("ds.run_footer.tokens_unknown", "token: {unknown}"),
    ("ds.run_footer.steps", "{count} bước"),
    ("ds.run_footer.steps_unknown", "… bước"),
    ("ds.run_footer.details", "Chi tiết run: {summary}"),
    // Status bar
    ("ds.status.connected", "Đã kết nối"),
    ("ds.status.reconnecting", "Đang kết nối lại"),
    ("ds.status.disconnected", "Mất kết nối"),
    ("ds.status.unknown", "Chưa rõ"),
    // A number the provider may or may not report
    ("ds.unknown.observed", "{value} (đo được)"),
    ("ds.unknown.estimated", "~{value} (ước tính)"),
    ("ds.unknown.words", "chưa rõ"),
];
