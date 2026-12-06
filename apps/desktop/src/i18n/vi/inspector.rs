//! The Vietnamese catalog of the inspector (`inspector.*`). The words are the ones the screens had
//! before the keys, unchanged: a key's text is the old literal, character for character.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // The pane: title, tabs, state of the run (inspector.title, inspector.tab, inspector.status)
    ("inspector.title", "Inspector"),
    ("inspector.run.title", "Run {id}"),
    ("inspector.content_label", "Nội dung inspector"),
    ("inspector.close", "Đóng inspector"),
    ("inspector.run.gone", "Run không còn dữ liệu"),
    ("inspector.run.started", "Bắt đầu {started}"),
    ("inspector.run.stale", "Dữ liệu tới lúc mất kết nối"),
    ("inspector.tab.overview", "Overview"),
    ("inspector.tab.timeline", "Timeline"),
    ("inspector.tab.tools", "Tools"),
    ("inspector.tab.raw", "Raw"),
    ("inspector.tab.raw_help", "Raw Events"),
    ("inspector.status.loading", "Đang tải run…"),
    ("inspector.status.running", "◐ Đang chạy"),
    ("inspector.status.completed", "✓ Hoàn tất"),
    ("inspector.status.interrupted", "Đã dừng"),
    ("inspector.status.failed", "⚠ Run lỗi"),
    // The reply of the fixture run (inspector.fixture, inspector.reply)
    ("inspector.fixture.bot", "Bot mô phỏng"),
    (
        "inspector.reply.truncated",
        "Hiển thị tối đa 64 KiB của câu trả lời; phần sau bị cắt.",
    ),
    // Overview: the cards and their rows (inspector.overview, inspector.section, inspector.metric)
    ("inspector.overview.run_of", "{title} → Run {id}"),
    ("inspector.section.timing", "Hiệu năng"),
    ("inspector.section.usage", "Usage"),
    ("inspector.metric.provider_model", "Provider / Model"),
    ("inspector.metric.account", "Account"),
    ("inspector.metric.native_session", "Native session"),
    ("inspector.metric.resume", "Resume"),
    ("inspector.metric.queue_wait", "Chờ trong hàng đợi"),
    ("inspector.metric.ttft", "TTFT"),
    ("inspector.metric.stream_time", "Thời gian stream"),
    ("inspector.metric.total_time", "Tổng thời gian"),
    ("inspector.metric.input_tokens", "Input tokens"),
    ("inspector.metric.output_tokens", "Output tokens"),
    ("inspector.metric.cost", "Chi phí"),
    ("inspector.metric.quota", "Quota"),
    // Why a number is unknown (the tooltip of the word "Unknown", inspector.reason)
    (
        "inspector.reason.provider_model",
        "Event chưa báo provider và model",
    ),
    (
        "inspector.reason.account",
        "Chưa tải được label account hoặc account đã bị xóa",
    ),
    (
        "inspector.reason.native_session",
        "Handle phiên provider chưa được expose",
    ),
    (
        "inspector.reason.resume",
        "Provider chưa báo run này có resume hay không",
    ),
    (
        "inspector.reason.queue_wait",
        "Hợp đồng chưa có event queued",
    ),
    ("inspector.reason.no_timestamp", "Thiếu mốc thời gian"),
    ("inspector.reason.usage", "Provider không báo số liệu"),
    ("inspector.reason.cost", "Provider không báo chi phí"),
    ("inspector.reason.quota", "Provider không báo quota"),
    // Timeline and Raw (inspector.events, inspector.raw)
    (
        "inspector.events.dropped",
        "Đã bỏ {dropped} event cũ nhất; chỉ giữ {kept} event gần nhất.",
    ),
    ("inspector.events.none", "Chưa có event"),
    ("inspector.raw.all", "Tất cả event"),
    ("inspector.raw.gone", "Event đã rời bộ đệm"),
    ("inspector.raw.redacted", "Đã redact {count} trường"),
    ("inspector.raw.copy_json", "Sao chép JSON"),
    // Tools (inspector.tool)
    ("inspector.tool.running", "Đang chạy"),
    ("inspector.tool.done", "Xong"),
    ("inspector.tool.failed", "Lỗi"),
    ("inspector.tool.duration", "{ms} ms (đo được)"),
    ("inspector.tool.collapse", "Thu gọn"),
    ("inspector.tool.expand", "Xem chi tiết"),
    (
        "inspector.tool.hidden",
        "Đã ẩn nội dung tool · {bytes} byte",
    ),
    ("inspector.tool.none", "Chưa có hoạt động tool"),
];
