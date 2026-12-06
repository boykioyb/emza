//! The Vietnamese catalog of the sentences of `safe_error` (`error.*`). The words are the ones the screens had
//! before the keys, unchanged: a key's text is the old literal, character for character.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Run errors (`safe_error`, `error.run.<code>`)
    ("error.run.provider_failed", "Provider thoát với lỗi."),
    ("error.run.timeout", "Run quá thời gian chờ."),
    ("error.run.auth_required", "Provider cần xác thực lại."),
    ("error.run.provider_quota", "Provider báo đã hết hạn mức."),
    (
        "error.run.session_not_found",
        "Provider không còn phiên để tiếp tục.",
    ),
    (
        "error.run.rate_limited",
        "Provider đang bị giới hạn tốc độ. Chưa rõ thời điểm thử lại.",
    ),
    ("error.run.billing", "Provider báo lỗi thanh toán."),
    (
        "error.run.network",
        "Provider không kết nối được tới dịch vụ.",
    ),
    (
        "error.run.cli_unsupported_version",
        "Phiên bản CLI của provider không được hỗ trợ.",
    ),
    ("error.run.cli_exited", "CLI của provider đã thoát."),
    (
        "error.run.no_leader",
        "Project này chưa có assistant được cấu hình.",
    ),
    (
        "error.run.interrupt_unsupported",
        "Provider không hỗ trợ dừng.",
    ),
    ("error.run.invalid_request", "Runtime từ chối yêu cầu này."),
    (
        "error.run.unsupported",
        "Runtime chưa hỗ trợ thao tác này. Hãy cập nhật runtime.",
    ),
    (
        "error.run.queue_full",
        "Hàng đợi của runtime đã đầy. Thử lại sau.",
    ),
    ("error.run.run_busy", "Runtime đang bận. Thử lại sau."),
    ("error.run.internal", "Runtime gặp lỗi nội bộ."),
    (
        "error.run.replay_unavailable",
        "Runtime không còn giữ phần lịch sử này.",
    ),
    (
        "error.run.disconnected",
        "Mất kết nối runtime trước khi run được xác nhận.",
    ),
    ("error.run.protocol", "Runtime trả lời sai giao thức."),
    (
        "error.run.run_lost",
        "Daemon dừng khi run đang chạy; trạng thái cuối chưa rõ.",
    ),
    ("error.run.failed", "Run đã kết thúc với lỗi."),
    ("error.run.unknown_state", "Trạng thái run không nhận ra."),
    ("error.run.unknown_error", "Run gặp lỗi."),
    (
        "error.bot.not_found",
        "Project hoặc trợ lý không còn tồn tại.",
    ),
    ("error.bot.invalid", "Cấu hình trợ lý không hợp lệ."),
    (
        "error.bot.account_required",
        "Provider này yêu cầu tài khoản.",
    ),
    (
        "error.bot.conflict",
        "Trợ lý đã thay đổi. Hãy tải lại rồi thử lại.",
    ),
    (
        "error.bot.unavailable",
        "Cài đặt trợ lý hiện không khả dụng.",
    ),
    (
        "error.bot.missing",
        "Project này chưa có trợ lý được cấu hình.",
    ),
    ("error.account.not_found", "Tài khoản không còn tồn tại."),
    ("error.account.invalid", "Yêu cầu tài khoản không hợp lệ."),
    (
        "error.account.in_use",
        "Tài khoản này vẫn đang được bot đã cấu hình sử dụng.",
    ),
    (
        "error.account.conflict",
        "Tài khoản đã thay đổi. Hãy tải lại rồi thử lại.",
    ),
    (
        "error.account.unavailable",
        "Tài khoản hiện không khả dụng.",
    ),
    ("error.action.sign_in_again", "Đăng nhập lại"),
    ("error.action.start_new_session", "Bắt đầu phiên mới"),
    ("error.action.configure_assistant", "Cấu hình trợ lý"),
];
