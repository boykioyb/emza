//! The Vietnamese catalog of the sidebar, the feed, cards, dialogs, projects, times (`workspace.*`). The words are the ones the screens had
//! before the keys, unchanged: a key's text is the old literal, character for character.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Times: how long ago, the day's heading, when something was made (workspace.time)
    ("workspace.time.ago.now", "vừa xong"),
    ("workspace.time.ago.minutes", "{count} phút"),
    ("workspace.time.ago.hours", "{count} giờ"),
    ("workspace.time.ago.days", "{count} ngày"),
    ("workspace.time.ago_said.minutes", "{count} phút trước"),
    ("workspace.time.ago_said.hours", "{count} giờ trước"),
    ("workspace.time.ago_said.days", "{count} ngày trước"),
    ("workspace.time.older", "Cũ hơn"),
    ("workspace.time.yesterday", "Hôm qua"),
    ("workspace.time.today", "Hôm nay"),
    ("workspace.time.made.today", "hôm nay lúc {clock}"),
    ("workspace.time.made.yesterday", "hôm qua lúc {clock}"),
    ("workspace.time.made.date", "ngày {date} lúc {clock}"),
    // Titles (workspace.title)
    ("workspace.title.untitled", "(không tên)"),
    // Projects: the switcher of the sidebar (workspace.project)
    ("workspace.project.named", "Dự án {name}"),
    ("workspace.project.switch", "Chuyển dự án"),
    ("workspace.project.menu", "Dự án"),
    ("workspace.project.group_count", "{count} group"),
    ("workspace.project.new", "Dự án mới"),
    ("workspace.project.rename", "Đổi tên dự án"),
    // Sidebar (workspace.sidebar)
    ("workspace.sidebar.list_label", "Danh sách group"),
    ("workspace.sidebar.settings", "Cài đặt"),
    ("workspace.sidebar.find", "Tìm"),
    ("workspace.sidebar.find_label", "Tìm group (⌘K)"),
    ("workspace.sidebar.new_group", "Group mới"),
    ("workspace.sidebar.stale", "Dữ liệu cũ"),
    (
        "workspace.sidebar.load_failed",
        "Không tải được danh sách group.",
    ),
    ("workspace.sidebar.empty", "Chưa có group nào."),
    ("workspace.sidebar.loading", "Đang tải các group…"),
    ("workspace.sidebar.section", "GROUP"),
    ("workspace.sidebar.section_name", "Group"),
    ("workspace.sidebar.group.threads", "{count} thread"),
    ("workspace.sidebar.group.active", "hoạt động {when}"),
    ("workspace.sidebar.group.unread", "có thay đổi mới"),
    // Main pane when no group is open (workspace.main)
    ("workspace.main.empty_title", "Chưa có group"),
    (
        "workspace.main.empty_hint",
        "Group gom các thread cùng chủ đề. Tạo group đầu tiên để bắt đầu.",
    ),
    ("workspace.main.create_group", "Tạo group"),
    ("workspace.main.pick_group", "Chọn một group ở thanh bên."),
    ("workspace.main.loading", "Đang tải các group…"),
    // Feed of a group (workspace.feed)
    ("workspace.feed.refresh_failed", "Chưa làm mới được: {note}"),
    ("workspace.feed.new_thread", "Thread mới"),
    ("workspace.feed.loading", "Đang tải các thread…"),
    (
        "workspace.feed.empty",
        "Chưa có thread. Viết tin nhắn bên dưới, hoặc bấm Thread mới.",
    ),
    (
        "workspace.feed.list_label",
        "Các thread của {title}, {count} thread",
    ),
    (
        "workspace.feed.composer.placeholder",
        "Bắt đầu thread trong {title}…",
    ),
    (
        "workspace.feed.composer.label",
        "Bắt đầu thread trong {title}",
    ),
    (
        "workspace.feed.composer.help",
        "Enter gửi · Shift+Enter xuống dòng",
    ),
    (
        "workspace.feed.composer.why.offline",
        "Chưa kết nối runtime",
    ),
    ("workspace.feed.composer.why.creating", "Đang tạo thread"),
    (
        "workspace.feed.composer.why.empty",
        "Nhập nội dung để bắt đầu",
    ),
    (
        "workspace.feed.composer.why.files_only",
        "Nhập nội dung đi kèm tệp để bắt đầu",
    ),
    ("workspace.feed.composer.send", "Bắt đầu thread"),
    (
        "workspace.feed.composer.offline",
        "Chưa kết nối runtime: vẫn gõ được, Gửi sẽ bật khi kết nối lại.",
    ),
    // Cards: a thread's row and a child thread's line (workspace.card)
    ("workspace.card.reply_count", "{count} reply"),
    ("workspace.card.created", "tạo {day}"),
    ("workspace.card.active", "hoạt động {when}"),
    ("workspace.card.answering", "đang trả lời"),
    ("workspace.card.chip.empty", "chưa có tin"),
    ("workspace.card.chip.replies", "{count} trả lời"),
    (
        "workspace.card.chip.replies_last",
        "{count} trả lời · cuối {at}",
    ),
    ("workspace.card.chip.last", "cuối {at}"),
    ("workspace.card.open_thread", "Xem thread"),
    // Dialogs: new project, rename, new group, new thread (workspace.dialog)
    ("workspace.dialog.close", "Đóng"),
    ("workspace.dialog.cancel", "Hủy"),
    (
        "workspace.dialog.bad_title",
        "Nhập tên từ 1 đến 200 ký tự (tối đa 512 byte).",
    ),
    ("workspace.dialog.busy.rename", "Đang đổi tên…"),
    ("workspace.dialog.busy.create", "Đang tạo…"),
    ("workspace.dialog.create_failed", "Không tạo được. {why}"),
    ("workspace.dialog.new_project.title", "Dự án mới"),
    (
        "workspace.dialog.new_project.description",
        "Mỗi dự án có các group riêng của nó.",
    ),
    ("workspace.dialog.new_project.label", "Tên dự án"),
    ("workspace.dialog.new_project.action", "Tạo dự án"),
    ("workspace.dialog.rename_project.title", "Đổi tên dự án"),
    (
        "workspace.dialog.rename_project.description",
        "Tên mới hiện ở thanh bên và ở đầu đường dẫn.",
    ),
    ("workspace.dialog.rename_project.label", "Tên dự án"),
    ("workspace.dialog.rename_project.action", "Đổi tên"),
    ("workspace.dialog.new_group.title", "Group mới"),
    (
        "workspace.dialog.new_group.description",
        "Gom các thread cùng chủ đề vào một nơi, ví dụ một ngày làm việc. Bạn có thể đổi tên.",
    ),
    ("workspace.dialog.new_group.label", "Tên group"),
    ("workspace.dialog.new_group.action", "Tạo group"),
    ("workspace.dialog.new_thread.title", "Thread mới"),
    (
        "workspace.dialog.new_thread.description",
        "Mỗi thread là một việc. Bạn có thể đổi tên.",
    ),
    ("workspace.dialog.new_thread.label", "Tiêu đề"),
    ("workspace.dialog.new_thread.action", "Tạo thread"),
];
