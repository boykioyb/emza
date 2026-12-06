//! The Vietnamese catalog of the thread: head, rows, messages, composer, live state (`chat.*`). The words are the ones the screens had
//! before the keys, unchanged: a key's text is the old literal, character for character.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Head of a thread: the line under its title and the opening event (chat.head)
    ("chat.head.child_of", "Thread con của {title}"),
    ("chat.head.in_group", "Trong {title}"),
    ("chat.head.no_messages", "chưa có tin"),
    ("chat.head.messages", "{count} tin"),
    ("chat.head.updated", "cập nhật {when}"),
    ("chat.head.opening", "Bạn tạo thread này"),
    ("chat.head.opening_when", "Bạn tạo thread này {when}"),
    ("chat.head.leader", "{name} nhận thread này"),
    // Transcript (chat.view)
    ("chat.view.transcript_label", "Danh sách tin nhắn"),
    ("chat.view.jump_latest", "Tin mới"),
    (
        "chat.view.retry_unavailable",
        "Không thể mở lại dữ liệu mẫu.",
    ),
    ("chat.view.fixture_note", "Dữ liệu mô phỏng"),
    ("chat.view.sent_files_label", "Tệp đính kèm"),
    ("chat.view.reply_loading", "Đang tải nội dung…"),
    ("chat.view.reply_unloaded", "Nội dung trả lời chưa tải."),
    ("chat.view.reply_load", "Tải nội dung"),
    ("chat.view.copy_code", "Sao chép mã"),
    (
        "chat.view.truncated",
        "Câu trả lời dài hơn giới hạn hiển thị nên đã được cắt.",
    ),
    // Status of a run, said over its reply (chat.state.status)
    ("chat.state.status.starting", "Đang khởi động…"),
    ("chat.state.status.streaming", "Đang trả lời"),
    ("chat.state.status.tool_running", "Đang chạy công cụ"),
    ("chat.state.status.interrupting", "Đang dừng…"),
    ("chat.state.status.stop_unconfirmed", "Dừng chưa xác nhận"),
    ("chat.state.status.interrupted", "Đã dừng"),
    ("chat.state.status.completed", "Hoàn tất"),
    ("chat.state.status.failed", "Lỗi"),
    // Why a run's tokens are unknown: the tooltip of its footer (chat.state.usage)
    ("chat.state.usage.not_reported", "Provider chưa báo usage"),
    ("chat.state.usage.incomplete", "Provider không báo đủ usage"),
    // Tool use folded under a reply (chat.tools)
    ("chat.tools.outcome.ok", "xong"),
    ("chat.tools.outcome.failed", "lỗi"),
    ("chat.tools.outcome.running", "đang chạy"),
    ("chat.tools.outcome.unknown", "không rõ kết quả"),
    ("chat.tools.summary.running", "Đang dùng công cụ · {name}"),
    ("chat.tools.summary.used", "Đã dùng {count} công cụ"),
    ("chat.tools.detail", "{name} · {outcome}"),
    // The hover actions under a reply (chat.actions)
    ("chat.actions.label", "Thao tác với câu trả lời"),
    ("chat.actions.copy", "Sao chép"),
    ("chat.actions.retry", "Thử lại"),
    ("chat.actions.inspect", "Xem run trong Inspector"),
    // Composer: field, toolbar, the reasons Gửi is off (chat.composer)
    (
        "chat.composer.placeholder.first_in",
        "Gửi tin đầu tiên vào {title}…",
    ),
    ("chat.composer.placeholder.first", "Gửi tin đầu tiên…"),
    ("chat.composer.placeholder.reply", "Trả lời trong thread…"),
    ("chat.composer.help", "Enter gửi · Shift+Enter xuống dòng"),
    ("chat.composer.label", "Nhập tin nhắn"),
    (
        "chat.composer.context.reason",
        "Provider này không báo mức dùng context.",
    ),
    (
        "chat.composer.identity",
        "Provider, account và model: {identity}",
    ),
    ("chat.composer.context.name", "Ngữ cảnh"),
    (
        "chat.composer.offline",
        "Chưa kết nối runtime: vẫn gõ được, Gửi sẽ bật khi kết nối lại.",
    ),
    ("chat.composer.send", "Gửi"),
    ("chat.composer.why.offline", "Chưa kết nối runtime"),
    ("chat.composer.why.running", "Đang có câu trả lời chạy"),
    ("chat.composer.why.empty", "Nhập nội dung để gửi"),
    (
        "chat.composer.why.files_only",
        "Nhập nội dung đi kèm tệp để gửi",
    ),
    ("chat.composer.stop", "Dừng"),
    ("chat.composer.stopping", "Đang dừng…"),
    ("chat.composer.retry_stop", "Thử dừng lại"),
    ("chat.composer.no_stop", "Provider không hỗ trợ dừng"),
    ("chat.composer.running", "Đang chạy…"),
    // The "Dừng rồi gửi?" dialog (chat.stop_send)
    ("chat.stop_send.title", "Dừng rồi gửi?"),
    (
        "chat.stop_send.description",
        "Câu trả lời đang chạy sẽ dừng. Tin nhắn trong ô soạn được gửi sau khi nó dừng; phần đã nhận vẫn giữ. Nếu runtime không xác nhận đã dừng thì tin nhắn không được gửi.",
    ),
    ("chat.stop_send.close", "Đóng"),
    ("chat.stop_send.cancel", "Hủy"),
    ("chat.stop_send.confirm", "Dừng rồi gửi"),
    // The composer's error line: a message that was not sent says why (chat.error, chat.refuse)
    (
        "chat.error.too_long",
        "Tin nhắn quá dài để gửi qua runtime ({size} KB > {max} KB). Hãy rút gọn; nội dung chưa bị cắt.",
    ),
    (
        "chat.error.retry_needs_empty",
        "Ô soạn đang có nội dung: gửi hoặc xoá nó rồi thử lại tin có tệp đính kèm.",
    ),
    (
        "chat.refuse.stop_unconfirmed",
        "Dừng chưa xác nhận nên tin nhắn chưa được gửi. Nội dung vẫn ở ô soạn.",
    ),
    (
        "chat.refuse.run_failed",
        "Câu trả lời kết thúc với lỗi nên tin nhắn chưa được gửi; bấm Gửi nếu muốn gửi. Nội dung vẫn ở ô soạn.",
    ),
    (
        "chat.refuse.draft_changed",
        "Nội dung ô soạn đã đổi sau khi bạn xác nhận nên tin nhắn chưa được gửi. Nội dung vẫn ở ô soạn.",
    ),
    (
        "chat.refuse.not_connected",
        "Chưa kết nối runtime nên tin nhắn chưa được gửi. Nội dung vẫn ở ô soạn.",
    ),
    // What the dialogs and the composers of the sidebar and the feed say when the runtime did not
    // take a request (chat.live); a refusal of the daemon's has its own sentence
    (
        "chat.live.old_daemon",
        "Runtime chưa hỗ trợ group. Hãy cập nhật runtime.",
    ),
    (
        "chat.live.old_daemon_projects",
        "Runtime chưa hỗ trợ dự án. Hãy cập nhật runtime.",
    ),
    (
        "chat.live.old_daemon_rename",
        "Runtime chưa hỗ trợ đổi tên dự án. Hãy cập nhật runtime.",
    ),
    (
        "chat.live.not_connected",
        "Chưa kết nối runtime. Thử lại khi đã kết nối.",
    ),
    (
        "chat.live.link_dropped",
        "Mất kết nối trước khi runtime trả lời. Xem feed trước khi tạo lại.",
    ),
    (
        "chat.live.no_answer",
        "Runtime chưa trả lời. Xem feed trước khi tạo lại.",
    ),
    (
        "chat.live.group_title_invalid",
        "Tên group không hợp lệ: cần từ 1 đến 512 byte và không có ký tự điều khiển.",
    ),
    (
        "chat.live.list_refused",
        "Runtime từ chối cách mở danh sách này. Hãy cập nhật runtime.",
    ),
    (
        "chat.live.cursor_stale",
        "Trang danh sách không còn hợp lệ. Mở lại để nạp lại.",
    ),
    (
        "chat.live.project_title_invalid",
        "Tên dự án không hợp lệ: cần từ 1 đến 512 byte và không có ký tự điều khiển.",
    ),
    (
        "chat.live.project_gone",
        "Dự án này không còn nữa. Mở lại danh sách dự án.",
    ),
];
