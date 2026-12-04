//! The Vietnamese catalog of the shell (`shell.*`): Settings, the header, the panes, the palette and the
//! toast. The words are the ones the screens had before the keys, unchanged.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Settings (shell.settings)
    ("shell.settings.title", "Cài đặt"),
    ("shell.settings.back", "Quay lại"),
    ("shell.settings.section.appearance", "Giao diện"),
    ("shell.settings.section.language", "Ngôn ngữ"),
    ("shell.settings.section.motion", "Chuyển động"),
    ("shell.settings.section.connection", "Kết nối"),
    ("shell.settings.row.theme", "Chủ đề"),
    ("shell.settings.row.density", "Mật độ"),
    ("shell.settings.row.contrast", "Tương phản cao"),
    ("shell.settings.row.language", "Ngôn ngữ"),
    ("shell.settings.row.motion", "Giảm chuyển động"),
    ("shell.settings.row.runtime", "Runtime"),
    ("shell.settings.row.status", "Trạng thái"),
    ("shell.settings.theme.auto", "Tự động"),
    ("shell.settings.theme.light", "Sáng"),
    ("shell.settings.theme.dark", "Tối"),
    (
        "shell.settings.theme.auto.help",
        "Theo giao diện của hệ thống",
    ),
    ("shell.settings.density.comfortable", "Thoải mái"),
    ("shell.settings.density.compact", "Gọn"),
    ("shell.settings.language.auto", "Tự động"),
    (
        "shell.settings.language.auto.help",
        "Theo ngôn ngữ của hệ thống",
    ),
    ("shell.settings.motion.system", "Theo hệ thống"),
    (
        "shell.settings.motion.system.on",
        "Theo hệ thống · đang bật",
    ),
    ("shell.settings.runtime.local", "Cục bộ"),
    ("shell.settings.runtime.mock", "Dữ liệu mô phỏng"),
    ("shell.settings.link.connected", "Đã kết nối"),
    ("shell.settings.link.reconnecting", "Đang kết nối lại"),
    ("shell.settings.link.disconnected", "Mất kết nối"),
    // Header: breadcrumb steps and the thread's tokens (shell.header)
    ("shell.header.go_to", "Đi tới {name}"),
    ("shell.header.inspector", "Inspector"),
    ("shell.header.tokens", "{count} token"),
    (
        "shell.header.tokens_total",
        "Tổng {tokens} token của thread, đo được",
    ),
    // Panes: grips, sidebar buttons, the rail (shell.grip, shell.sidebar, shell.rail)
    ("shell.grip.sidebar", "Chỉnh độ rộng thanh bên"),
    ("shell.grip.inspector", "Chỉnh độ rộng inspector"),
    ("shell.sidebar.open", "Mở thanh bên"),
    ("shell.sidebar.collapse", "Thu gọn thanh bên"),
    ("shell.sidebar.close", "Đóng thanh bên"),
    ("shell.rail.new_thread", "Thread mới"),
    ("shell.rail.find", "Tìm"),
    ("shell.rail.settings", "Cài đặt"),
    // The main pane before a thread is open (shell.empty, shell.main)
    ("shell.empty.title", "Chưa có project"),
    (
        "shell.empty.hint",
        "Tạo project để bắt đầu với một bot {bot}.",
    ),
    ("shell.empty.create", "Tạo project"),
    ("shell.main.connecting", "Đang kết nối runtime…"),
    ("shell.main.no_data", "Không có dữ liệu để hiển thị."),
    ("shell.main.opening_thread", "Đang mở thread…"),
    // The ⌘K palette (shell.palette)
    ("shell.palette.title", "Bảng lệnh"),
    ("shell.palette.close", "Đóng"),
    ("shell.palette.new_thread", "Thread mới"),
    ("shell.palette.open_settings", "Mở cài đặt"),
    ("shell.palette.open_now", "Đang mở"),
    ("shell.palette.list_label", "Lệnh và thread"),
    ("shell.palette.empty", "Không có lệnh hay group khớp"),
    ("shell.palette.placeholder", "Gõ lệnh hoặc tên thread"),
    ("shell.palette.filter_label", "Lọc lệnh và thread"),
    // The toast of a copy (shell.toast)
    ("shell.toast.copied", "Đã sao chép"),
    ("shell.toast.copy_failed", "Không sao chép được"),
    ("shell.toast.region", "Thông báo"),
];
