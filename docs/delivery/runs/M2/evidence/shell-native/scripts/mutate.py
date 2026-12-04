#!/usr/bin/env python3
"""Lô 15 mutation check: each mutation changes one anchored line in a scratch git worktree of HEAD
and must turn `cargo test -p emza-desktop -p emza-design-system` red. The worktree shares the
repo's CARGO_TARGET_DIR (only the workspace crates rebuild); after the run the sources are
`touch`ed so the main checkout rebuilds cleanly.
Usage (repo root): python3 docs/delivery/runs/M2/evidence/shell-native/scripts/mutate.py [id-prefix]
Writes mutation.log next to the README."""
import subprocess, sys, pathlib, os, shutil

ROOT = pathlib.Path(__file__).resolve().parents[7]
EV = ROOT / "docs/delivery/runs/M2/evidence/shell-native"
WT = pathlib.Path("/tmp/emza-l15-mut")
HEAD = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, text=True).strip()

A = "crates/design-system/src/components/avatar.rs"
SB = "apps/desktop/src/workspace/sidebar.rs"
HD = "apps/desktop/src/shell/header.rs"
CD = "apps/desktop/src/workspace/card.rs"
TM = "apps/desktop/src/workspace/time.rs"
SH = "apps/desktop/src/shell/mod.rs"
MB = "crates/design-system/src/components/message_bubble.rs"
UK = "crates/design-system/src/components/unknown.rs"
CV = "apps/desktop/src/chat/view.rs"
LV = "apps/desktop/src/chat/live.rs"
WS = "apps/desktop/src/workspace/state.rs"
CS = "apps/desktop/src/chat/state.rs"
HD2 = "apps/desktop/src/chat/head.rs"
RW = "apps/desktop/src/chat/rows.rs"
RF = "crates/design-system/src/components/run_footer.rs"
NV = "apps/desktop/src/workspace/nav.rs"
PJ = "apps/desktop/src/workspace/projects.rs"
PF = "apps/desktop/src/shell/prefs.rs"
SU = "apps/desktop/src/slice_ui.rs"
FD = "apps/desktop/src/workspace/feed.rs"
TH = "crates/design-system/src/theme.rs"
IC = "crates/design-system/src/components/icon.rs"
CT = "crates/design-system/src/components/composer_toolbar.rs"
OC = "crates/design-system/src/opencode.rs"
VW = "apps/desktop/src/shell/view.rs"
LB = "crates/design-system/src/lib.rs"
SBAR = "crates/design-system/src/components/status_bar.rs"
AT = "apps/desktop/src/attach.rs"
UI = "apps/desktop/src/attach/ui.rs"
CP = "apps/desktop/src/chat/composer.rs"
AC = "crates/design-system/src/components/attachment_chip.rs"

M = [
 ("L15/avatar-tint-from-name", A, ".unwrap_or(&self.name)", ".map(|_| self.name.as_str()).unwrap_or(&self.name)"),
 ("L15/avatar-two-tints", A, "% TINTS", "% 2"),
 ("L15/avatar-letter-in-ink", A, ".color(theme.text)\n                    .a11y_hidden(),", ".color(ink)\n                    .a11y_hidden(),"),
 ("L15/avatar-ink-repeats", A, "theme.text_secondary,\n        ][self.slot()]", "theme.accent_text,\n        ][self.slot()]"),
 ("L15/find-row-does-nothing", SB, "crate::shell::actions::open_palette_tx(s, tx);", "();"),
 ("L15/find-row-leaves-drawer-open", SB, "s.drawer_open = false;", "();"),
 ("L15/badge-keyed-by-title", SB, ".keyed(row.id.clone())", ".keyed(row.title.clone())"),
 ("L15/group-row-second-line", SB, ".selected(open)", ".selected(open)\n        .subtitle(\"x\")"),
 ("L15/crumb-without-project", HD, ".label(path_label(project, &crumbs))", ".label(path_label(\"\", &crumbs))"),
 ("L15/crumb-last-step-not-bold", HD, ".font(f.ui_medium)", ".font(f.ui)"),
 ("L15/heading-on-every-row", CD, "if above.is_some_and(|above| time::same_day(above, own)) {", "if false {"),
 ("L15/right-time-is-creation", CD, ".or(card.created_at.as_deref())", ".filter(|_| false).or(card.created_at.as_deref())"),
 ("L15/child-link-no-surface", CD, ".fill(theme.surface)", ".fill(rune::Color::TRANSPARENT)"),
 ("L15/yesterday-as-days", TM, '1 => Some("hôm qua".to_owned()),', '1 => Some("1 ngày trước".to_owned()),'),
 ("L15/hours-as-half-hours", TM, 'seconds / 3600));', 'seconds / 1800));'),
 ("L15/times-never-tick", SH, "changed |= tick_times(s, tx);", ""),
 ("L15/bot-header-without-name", MB, 'format!("{name} · {time}")', 'format!("{time}")'),
 ("L15/observed-in-english", UK, 'format!("{v} (đo được)")', 'format!("{v} (observed)")'),
 ("L15/unknown-context-as-number", UK, '"chưa rõ";', '"0";'),
 ("L15/meta-not-aligned", CV, ".ml(-footer_outdent(theme))", ".ml(0.0)"),
 ("L15/tools-line-bright", CV, "kit.c.std_text = theme.text_secondary;", "kit.c.std_text = theme.text;"),
 # Lô 14.2 (project switcher): run with the prefix L142
 ("L142/list-ignores-project", LV, "Some(project) => client.list_groups_in(project, None, None).ok(),", "Some(_) => client.list_groups(None, None).ok(),"),
 ("L142/create-ignores-project", LV, "Some(project) => client.create_group_in(project, title).ok(),", "Some(_) => client.create_group(title).ok(),"),
 ("L142/switcher-for-an-old-daemon", WS, "self.projects_load == Load::Loaded && !self.projects.is_empty()", "!self.projects.is_empty() || self.projects_load != Load::Loaded"),
 ("L142/pending-groups-kept-on-switch", LV, ".retain(|_, pending| !matches!(pending, Pending::Groups { .. }));", ".retain(|_, _| true);"),
 ("L142/switch-keeps-the-route", WS, "        self.route = None;\n        self.back.clear();\n        self.project_switched = true;", "        self.back.clear();\n        self.project_switched = true;"),
 ("L142/groups-of-the-project-left-lost", WS, ".insert(old, std::mem::take(&mut self.groups));", ".insert(old, Vec::new());"),
 ("L142/saved-project-ignored", WS, ".or_else(|| prefer.filter(|id| listed(id)).map(str::to_owned))", ".or_else(|| None)"),
 ("L142/menu-without-a-tick", PJ, ".checked(selected)", ".checked(false)"),
 ("L142/trigger-not-pressed-by-enter", PJ, ".press_on_return()", ""),
 ("L142/pick-closes-the-drawer", NV, "pub fn pick_project(s: &mut State, tx: &mut Tx, id: &str) {\n    s.project_menu_open = false;", "pub fn pick_project(s: &mut State, tx: &mut Tx, id: &str) {\n    s.project_menu_open = false;\n    s.drawer_open = false;"),
 ("L142/late-group-into-the-screen", WS, "Some(id) if Some(id) != current.as_ref() =>", "Some(id) if false =>"),
 ("L142/late-project-moves-the-user", LV, "                    if s.ws.dialog_answered(ticket) {\n                        s.ws.select_project(&project.project_id);", "                    s.ws.dialog_answered(ticket);\n                    {\n                        s.ws.select_project(&project.project_id);"),
 ("L142/stale-cursor-retried-for-ever", LV, "            && !self.cursor_retried\n", ""),
 ("L142/late-groups-into-the-next-project", LV, "        if project != self.listed_project(s) {\n            return;\n        }", ""),
 ("L142/menu-is-not-an-overlay", "apps/desktop/src/shell/actions.rs", " || s.project_menu_open || s.ws.dialog.is_some()", " || s.ws.dialog.is_some()"),
 ("L142/project-create-never-times-out", LV, "                    Pending::CreateProject { ticket }\n                    | Pending::CreateGroup { ticket, .. }\n                    | Pending::CreateThread { ticket, .. },", "                    Pending::CreateGroup { ticket, .. }\n                    | Pending::CreateThread { ticket, .. },"),
 ("L142/in-calls-without-a-listed-project", LV, "        s.ws.has_projects().then(|| s.ws.project.clone()).flatten()", "        s.ws.project.clone()"),
 ("L142/relist-keeps-the-old-screen", WS, "        if self.project != chosen {\n            self.switch_to(chosen);\n        }", "        if self.project != chosen {\n            self.project = chosen;\n            self.project_switched = true;\n        }"),
 ("L142/fixture-overwrites-the-saved-project", "apps/desktop/src/shell/state.rs", ".and_then(|_| self.ws.project.clone())", ".and_then(|_| None::<String>).or_else(|| self.ws.project.clone())"),
 ("L142/unsafe-project-id-kept", PF, ".all(|b| b.is_ascii_graphic())", ".all(|_| true)"),
 # Lô 14.3 UI (rename project): run with the prefix L143
 ("L143/rename-sends-title-as-id", LV, "client.rename_project(project, title).ok()", "client.rename_project(title, project).ok()"),
 ("L143/unsupported-rename-says-the-generic-sentence", LV, "        return OLD_DAEMON_RENAME;", "        return OLD_DAEMON_PROJECTS;"),
 ("L143/rename-counts-as-activity", WS, "            row.title = title::display(&project.title);", "            row.title = title::display(&project.title);\n            row.last_activity_at = project.last_activity_at.clone();"),
 ("L143/same-name-is-sent", WS, ".any(|row| row.id == project && row.title == name)", ".any(|_| false)"),
 ("L143/rename-never-times-out", LV, "                    | Pending::RenameProject { ticket }\n                    | Pending::CreateGroup { ticket, .. }\n                    | Pending::CreateThread { ticket, .. },", "                    | Pending::CreateGroup { ticket, .. }\n                    | Pending::CreateThread { ticket, .. },"),
 ("L143/rename-dialog-starts-empty", WS, "self.begin(Dialog::RenameProject { project }, name)", "self.begin(Dialog::RenameProject { project }, String::new())"),
 ("L143/gone-project-not-relisted", LV, "                    && error.message == emza_protocol::INVALID_PROJECT\n                {\n                    self.relist_projects = true;", "                    && error.message == emza_protocol::INVALID_PROJECT\n                {\n                    let _ = ();"),
 # Lô 16 (Thread mới and the composers): run with the prefix L16
 ("L16/thread-moi-is-a-boxed-button", SU, "ButtonVariant::GhostMuted", "ButtonVariant::Neutral"),
 ("L16/thread-moi-loses-its-pen", SU, ".icon(glyph)\n        .help(help)", ".help(help)"),
 ("L16/thread-moi-loses-its-shortcut-hint", FD, 'Some("⌘N"),', "None,"),
 ("L16/feed-invents-a-context-line", FD, "    let toolbar = ComposerToolbar::view(\n        theme,\n        None,", '    let toolbar = ComposerToolbar::view(\n        theme,\n        Some(text("Ngữ cảnh: chưa rõ").key("composer-context")),'),
 ("L16/light-composer-is-the-blue-layer", TH, "        } else {\n            self.window\n        }\n    }\n\n    /// Hairline", "        } else {\n            self.kit().c.layer_01\n        }\n    }\n\n    /// Hairline"),
 ("L16/send-off-is-the-accent-faded", IC, "(true, true) => crate::kit::quiet_primary(theme),", "(true, true) => crate::kit::primary(theme, false),"),
 ("L16/toolbar-attach-key-differs", CT, ".key(Self::ATTACH)", '.key("attach")'),
 ("L16/feed-send-named-gui", FD, 'ComposerToolbar::send(theme, "Bắt đầu thread", why)', 'ComposerToolbar::send(theme, "Gửi", why)'),
 # Lô 19 (OpenCode theme as the base): run with the prefix L19
 ("L19/kit-is-seeded-again", TH, "if self.contrast != Contrast::High {", "if false {"),
 ("L19/high-contrast-gets-the-themes-kit", TH, "if self.contrast != Contrast::High {", "if true {"),
 ("L19/palette-is-the-old-seed", LB, "(Contrast::Standard, dark) => opencode::standard(dark),", "(Contrast::Standard, true) => &SEED_DARK,\n        (Contrast::Standard, false) => &SEED_LIGHT,"),
 ("L19/aa-floor-dropped", OC, "if layers.iter().all(|layer| theme.contrast(*layer) >= 4.5) {", "if true {"),
 ("L19/success-without-fallback", OC, "success: text(rgb(c.success.fg), seed.success),", "success: rgb(c.success.fg),"),
 ("L19/focus-ring-colour-lost", OC, "k.c.border_focus = focus;", "let _ = focus;"),
 ("L19/avatar-own-palette", A, "crate::opencode::tints(theme.dark)[self.slot()]", "(theme.kit().alpha(Self::hc_inks(theme)[self.slot()], HC_TILE_ALPHA), theme.text)"),
 ("L19/app-without-the-fonts", SH, "fonts: emza_design_system::FONTS,", "fonts: &[],"),
 ("L19/connected-dot-is-the-accent", SBAR, "Health::Connected => theme.success,", "Health::Connected => theme.accent_text,"),
 # Lô 20 (the thread as a Slack thread): run with the prefix L20
 ("L20/message-time-dropped", MB, "if !self.time.is_empty() {", "if false {"),
 ("L20/message-name-is-dim", MB, '.key("message-name")\n                    .font(f.ui_medium)\n                    .color(theme.text)', '.key("message-name")\n                    .font(f.ui_medium)\n                    .color(theme.text_secondary)'),
 ("L20/user-is-named-bot", MB, 'Self::User => "Bạn",', 'Self::User => "Bot",'),
 ("L20/chip-is-the-column-wide", CD, ".max_w(size::CHAT_COLUMN - MessageBubble::INDENT)", ".w_full()\n        .max_w(size::CHAT_COLUMN - MessageBubble::INDENT)"),
 ("L20/chip-not-indented", CV, ".pl(MessageBubble::INDENT)", ".pl(0.0)"),
 ("L20/blank-line-under-the-name", CV, ".mb(-space::SM)", ""),
 # Lô 17.1 (badges, header, feed): run with the prefix L17
 ("L17/badge-keeps-a-low-contrast-tile", OC, "if rgb(letter).contrast(rgb(tile)) < LETTER_CONTRAST {", "if false {"),
 ("L17/badge-loses-its-edge", A, ".border(1.0, edge)", ".border(0.0, edge)"),
 ("L17/header-gets-settings-back", VW, "        .child(inspector)\n}", "        .child(inspector)\n        .child(icon_button(p, \"settings-open\", &icons::SETTINGS, \"Cài đặt\", Some(\"⌘,\")))\n}"),
 ("L17/rail-has-no-search", VW, 'icon_button(p, "rail-find", &icons::SEARCH, "Tìm", Some("⌘K"))', 'icon_button(p, "rail-search", &icons::SEARCH, "Tìm", Some("⌘K"))'),
 ("L17/times-keep-trước", TM, '86_400..604_800 => format!("{} ngày", seconds / 86_400),', '86_400..604_800 => format!("{} ngày trước", seconds / 86_400),'),
 ("L17/a-fortnight-of-days", TM, "86_400..604_800 =>", "86_400..1_209_600 =>"),
 ("L17/heading-on-every-row", CD, "(above != Some(own)).then(|| own.label())", "Some(own.label())"),
 ("L17/count-not-in-the-lists-name", FD, '"Các thread của {title}, {} thread"', '"Các thread của {title}, {} nhóm"'),
 ("L17/rows-are-34", CD, "pub const ROW_HEIGHT: f32 = 32.0;", "pub const ROW_HEIGHT: f32 = 34.0;"),
 ("L17/failed-feed-looks-empty", FD, "                            .color(if failed {\n                                theme.danger", "                            .color(if false {\n                                theme.danger"),
 ("L17/headings-not-reread", FD, "        headings_version(ws, group),", "        0,"),
 ("L17/estimated-tokens-in-the-total", CS, "Reported::Observed(tokens) => total.checked_add", "Reported::Observed(tokens) | Reported::Estimated(tokens) => total.checked_add"),
 ("L17/total-with-older-runs-unloaded", CS, "if self.runs.is_empty() || self.older_available || self.replaying() {", "if self.runs.is_empty() || self.replaying() {"),
 ("L17/header-tokens-on-settings", VW, "let tokens = (!s.settings_open && crate::chat::shown(s))", "let tokens = (crate::chat::shown(s))"),
 # Lô 21 (the thread form of the owner-approved mockup): run with the prefix L21
 ("L21/opening-shown-while-older-runs-may-come", RW, "if !chat.runs_may_come_before() {", "if true {"),
 ("L21/no-opening-row", RW, "grouped.splice(0..0, [Row::Opening, Row::Leader]);", "();"),
 ("L21/cards-are-not-grouped", RW, "(Row::Cards(more), Some(Row::Cards(cards))) => cards.extend(more),", "(Row::Cards(more), Some(Row::Cards(cards))) if false => cards.extend(more),"),
 ("L21/cards-row-key-by-nothing-it-follows", RW, 'Some(Row::Opening | Row::Leader) => "opening".to_owned(),', 'Some(Row::Opening | Row::Leader) => "start".to_owned(),'),
 ("L21/opening-without-the-time", HD2, 'Some(when) => format!("Bạn tạo thread này {when}"),', 'Some(_) => "Bạn tạo thread này".to_owned(),'),
 ("L21/unknown-messages-as-none-yet", HD2, "        None => {}\n    }\n    if runs.is_some_and(|runs| runs > 0)", "        None => parts.push(\"chưa có tin\".to_owned()),\n    }\n    if runs.is_some_and(|runs| runs > 0)"),
 ("L21/update-claimed-without-messages", HD2, "runs.is_some_and(|runs| runs > 0)", "true"),
 ("L21/chip-says-zero-replies", CD, 'Some(0) => Some("chưa có tin".to_owned()),', 'Some(0) => Some("0 trả lời".to_owned()),'),
 ("L21/placeholder-always-a-reply", CV, '(true, Some(title)) => format!("Gửi tin đầu tiên vào {title}…"),', '(true, Some(_)) => "Trả lời trong thread…".to_owned(),'),
 ("L21/composer-follows-the-content", CV, "        .grow(1.0)\n        .min_h(0.0)\n        .scroll(ScrollSpec::stick_bottom())", "        .shrink()\n        .min_h(0.0)\n        .scroll(ScrollSpec::stick_bottom())"),
 ("L21/status-note-at-the-right", SBAR, "bar = bar.children(middle.take()).child(el().grow(1.0).min_w(0.0));", "bar = bar.child(el().grow(1.0).min_w(0.0)).children(middle.take());"),
 ("L21/group-label-renamed", SB, 'kit::SidebarHeader::new("GROUP")', 'kit::SidebarHeader::new("Nhóm")'),
 ("L21/footer-keeps-the-old-wording", RF, 'Reported::Observed(value) => format!("{value} token (đo được)"),', 'Reported::Observed(value) => format!("tokens: {value} (đo được)"),'),
 ("L21/path-keeps-the-threads-title", HD, "if on_thread {\n        steps.pop();\n    }", "if false {\n        steps.pop();\n    }"),
 ("L21/link-keeps-a-border", CD, ".radius(radius::MD)\n        .hover_group()", ".radius(radius::MD)\n        .border(1.0, theme.border)\n        .hover_group()"),
 ("L21/link-title-not-bold", CD, '.key("title")\n                .font(f.link)', '.key("title")\n                .font(f.ui)'),
 ("L21/link-without-the-last-time", CD, 'Some(last) => format!("{runs} trả lời · {last}"),', 'Some(_) => format!("{runs} trả lời"),'),
 ("L21/links-spread-out", CV, ".gap(LINK_GAP)", ".gap(8.0)"),
 ("L21/link-is-taller", CD, "const CHIP_HEIGHT: f32 = 26.0;", "const CHIP_HEIGHT: f32 = 30.0;"),

 # Lô 18 (attachments in the composers): run with the prefix L18
 ("L18/over-limit-file-is-read", AT, "if !limits.allows(size) {\n        return Stage::TooLarge", "if false {\n        return Stage::TooLarge"),
 ("L18/count-limit-ignored", AT, "None if self.live_count() >= limits.max_per_message as usize => Stage::OverCount,", "None if false => Stage::OverCount,"),
 ("L18/unknown-support-offers-files", AT, "Self::Unknown | Self::Unsupported => None,", "Self::Unsupported => None,\n            Self::Unknown => Some(AttachmentLimits::default()),"),
 ("L18/old-daemon-keeps-the-paperclip", AT, "Self::Unsupported => Some(UNSUPPORTED),", "Self::Unsupported => None,"),
 ("L18/uploading-counts-as-stored", AT, ".all(|item| matches!(item.stage, Stage::Done(_)))", ".all(|item| matches!(item.stage, Stage::Done(_) | Stage::Uploading(_)))"),
 ("L18/ids-in-reverse-order", AT, "self.items\n            .iter()\n            .filter_map(|item| match &item.stage {\n                Stage::Done(summary) => Some(summary.attachment_id.clone()),", "self.items\n            .iter()\n            .rev()\n            .filter_map(|item| match &item.stage {\n                Stage::Done(summary) => Some(summary.attachment_id.clone()),"),
 ("L18/sent-chips-stay-in-the-composer", AT, "                false\n            }\n            _ => true,", "                true\n            }\n            _ => true,"),
 ("L18/spent-id-is-reused", AT, "Some(id) if stored => Stage::Done(", "Some(id) => Stage::Done("),
 ("L18/link-loss-is-final", AT, "UploadStatus::Failed(failure) if failure.code == emza_client::UPLOAD_LINK_LOST => {", "UploadStatus::Failed(failure) if false => {"),
 ("L18/removed-upload-never-cancelled", AT, "let item = self.items.remove(at);\n        if let Stage::Uploading(upload) = item.stage {\n            self.orphans.push(Orphan {\n                upload,\n                cancelled: false,", "let item = self.items.remove(at);\n        if let Stage::Uploading(upload) = item.stage {\n            self.orphans.push(Orphan {\n                upload,\n                cancelled: true,"),
 ("L18/room-never-given-back", AT, "if matches!(item.stage, Stage::OverCount) {", "if false {"),
 ("L18/empty-file-is-uploaded", AT, "&& size == 0", "&& size == 123456789"),
 ("L18/size-over-the-limit-rounds-down", AT, "(bytes * 10).div_ceil(MIB)", "(bytes * 10) / MIB"),
 ("L18/retry-resends-the-spent-ids", CS, "self.attach.restore(files, false);", "self.attach.restore(files, true);"),
 ("L18/refused-start-loses-the-files", CS, "self.attach.restore(files, stored);", "let _ = (files, stored);"),
 ("L18/invalid-id-is-kept", CS, 'error.code != "disconnected" && error.message != INVALID_ATTACHMENT', "true"),
 ("L18/history-file-can-be-retried", CS, "self.files.iter().all(|file| file.source.is_some())", "true"),
 ("L18/provider-no-is-ignored", CS, "&& (self.attach.is_empty() || self.provider_attachments() != Some(false))", "&& (true)"),
 ("L18/unknown-provider-is-a-yes", CS, ".and_then(|run| run.provider_attachments)", ".and_then(|run| run.provider_attachments.or(Some(true)))"),
 ("L18/id-sent-before-the-answer", LV, "if !files.is_empty() && s.attach.limits().is_none() {", "if false {"),
 ("L18/probe-once-per-process", LV, "            self.attach_asked = false;\n            s.attach = Support::Unknown;", "            s.attach = Support::Unknown;"),
 ("L18/replies-not-offered-to-uploads", LV, "if self.attach_accept(s, &reply) {", "if false {"),
 ("L18/feed-uploads-not-driven", LV, "        f(&mut chat.attach);\n    }\n    ws.each_attach(f);", "        f(&mut chat.attach);\n    }\n    let _ = ws;"),
 ("L18/left-thread-uploads-not-driven", LV, "    for chat in parked.values_mut() {\n        f(&mut chat.attach);\n    }", "    for chat in parked.values_mut() {\n        let _ = chat;\n    }"),
 ("L18/poll-rests-while-a-file-goes-up", LV, "            || self.attach_busy(s)\n", ""),
 ("L18/feed-first-message-drops-the-files", LV, "chat.attach.restore(files, true);", "let _ = files;"),
 ("L18/feed-ignores-a-file-in-flight", WS, "            || !feed.attach.send_ready()\n", ""),
 ("L18/pasted-files-not-taken", UI, "    if !content.files().is_empty() {", "    if false {"),
 ("L18/paste-eats-text-beside-an-image", UI, "content.text().is_empty()\n        && let Some(image)", "true\n        && let Some(image)"),
 ("L18/dropped-files-not-taken", UI, "add_paths(s, &on_drop, paths.to_vec(), tx);", "();"),
 ("L18/focus-left-on-the-paperclip", CP, "    tx.focus(INPUT, tx.focus_visible());\n}", "}"),
 ("L18/sent-chips-have-a-remove", CV, "chip.view_sent(theme)", "chip.view(theme)"),
 ("L18/poll-slow-while-a-file-goes-up", LV, "        if flowing && s.connection == Some(Connection::Connected) {\n            Duration::ZERO", "        if false {\n            Duration::ZERO"),
 ("L18/focus-not-handed-back-when-dung-goes", CP, "if tx.focused() == Some(STOP_RUN) && !chat.runs.last().is_some_and(Run::can_stop) {", "if false {"),
 ("L18/progress-not-redrawn", AT, "        changed |= self\n            .items\n            .iter()\n            .any(|item| matches!(item.stage, Stage::Uploading(_)));\n", ""),
 ("L18/sent-chip-frame-has-a-remove", AC, "    pub fn view_sent(&self, theme: &Theme) -> El {\n        self.card(theme)\n    }", "    pub fn view_sent(&self, theme: &Theme) -> El {\n        self.card(theme).child(Self::remove_button(theme, &self.name))\n    }"),

 # Lô 21.1 (the code block's copy button in its top-right corner): run with the prefix LCC
 ("LCC/button-at-the-bottom", CV, ".pin(None, Some(COPY_INSET), Some(COPY_INSET), None)", ".pin(None, None, Some(COPY_INSET), Some(COPY_INSET))"),
 ("LCC/button-at-the-left", CV, ".pin(None, Some(COPY_INSET), Some(COPY_INSET), None)", ".pin(Some(COPY_INSET), Some(COPY_INSET), None, None)"),
 ("LCC/button-back-in-a-row-under-the-block", CV, ".pin(None, Some(COPY_INSET), Some(COPY_INSET), None)", ".ml(0.0)"),
 ("LCC/button-always-shown", CV, "        .radius(radius::MD)\n        .group_opacity(0.0, 1.0)", "        .radius(radius::MD)\n        .group_opacity(1.0, 1.0)"),
 ("LCC/button-without-the-blocks-fill", CV, ".fill(theme.kit().c.layer_01)", ".fill(rune::Color::TRANSPARENT)"),
 ("LCC/button-renamed", CV, 'IconButton::new(&icons::COPY, "Sao chép mã")', 'IconButton::new(&icons::COPY, "Sao chép")'),
 ("LCC/button-copies-nothing", CV, "crate::shell::toast::copy(tx, source.clone());", "crate::shell::toast::copy(tx, String::new());"),

 # Lô 18.1 (attachments as two-line cards): run with the prefix LAC
 ("LAC/card-is-wider", AC, "pub const CARD_WIDTH: f32 = 196.0;", "pub const CARD_WIDTH: f32 = 200.0;"),
 ("LAC/card-is-taller", AC, "pub const CARD_HEIGHT: f32 = 44.0;", "pub const CARD_HEIGHT: f32 = 48.0;"),
 ("LAC/icon-cell-is-bigger", AC, "const ICON_CELL: f32 = 28.0;", "const ICON_CELL: f32 = 32.0;"),
 ("LAC/icon-cell-is-not-sunk", AC, ".fill(theme.inset())", ".fill(theme.field())"),
 ("LAC/card-is-the-grey-layer", AC, ".fill(theme.field())", ".fill(theme.surface)"),
 ("LAC/red-card-keeps-the-file-icon", AC, "let bad = self.is_bad();", "let bad = false;"),
 ("LAC/refusal-keeps-the-loi-prefix", AC, "AttachmentState::Error { reason } => Some(reason.clone()),", 'AttachmentState::Error { reason } => Some(format!("Lỗi: {reason}")),'),
 ("LAC/second-line-never-red", AC, "        if self.is_bad() {\n            theme.danger", "        if false {\n            theme.danger"),
 ("LAC/second-line-in-the-edge-colour", AC, "        } else {\n            theme.kit().c.std_text\n        }", "        } else {\n            theme.border\n        }"),
 ("LAC/name-in-the-body-grey", AC, ".color(c.text_strong)", ".color(c.std_text)"),
 ("LAC/name-not-semibold", AC, ".font(fonts.link.lh(18.0))", ".font(fonts.ui.lh(18.0))"),
 ("LAC/red-card-has-a-red-edge", AC, ".border(edge_width, edge)", ".border(edge_width, if bad { theme.danger } else { edge })"),
 ("LAC/no-tooltip", AC, ".help(self.tooltip())", ".help(String::new())"),
 ("LAC/size-said-twice-in-the-name", AC, "if !self.size.is_empty() && !said {", "if !self.size.is_empty() {"),
 ("LAC/name-wraps-instead-of-a-cut", AC, "                .color(c.text_strong)\n                .truncate(),", "                .color(c.text_strong)\n                .wrap(),"),
 ("LAC/second-line-wraps-instead-of-a-cut", AC, "                    .color(self.detail_color(theme))\n                    .truncate(),", "                    .color(self.detail_color(theme))\n                    .wrap(),"),
 ("LAC/lines-push-the-remove-out", AC, "col().grow(1.0).min_w(0.0).child(", "col().grow(1.0).child("),
 ("LAC/remove-is-the-big-button", AC, "            .compact()\n            .view(theme)\n            .key(\"chip-remove\")", "            .view(theme)\n            .key(\"chip-remove\")"),
 ("LAC/compact-is-still-28", IC, "if self.compact {\n                ControlSize::Regular", "if false {\n                ControlSize::Regular"),
 ("LAC/inset-is-the-card-fill", TH, "crate::opencode::inset(self.dark)", "self.surface"),
 ("LAC/dark-edge-is-the-weak-one", TH, "        if self.dark || self.contrast == Contrast::High {\n            (self.border_width(), self.border)", "        if self.contrast == Contrast::High {\n            (self.border_width(), self.border)"),
 ("LAC/high-contrast-edge-is-thin", TH, "        if self.dark || self.contrast == Contrast::High {\n            (self.border_width(), self.border)", "        if self.dark || self.contrast == Contrast::High {\n            (1.0, self.border)"),
 ("LAC/cards-are-4-apart", UI, "        .gap(space::SM)\n        .flex_wrap();\n    for (key, chip)", "        .gap(space::XS)\n        .flex_wrap();\n    for (key, chip)"),
 ("LAC/provider-line-always", UI, "if attach.provider_may_not_read(provider) {", "if true {"),
 ("LAC/provider-line-too-low", UI, "const NOTE_GAP: f32 = 6.0;", "const NOTE_GAP: f32 = 8.0;"),
 ("LAC/provider-line-not-in-warning", UI, "                .font(theme.fonts().caption)\n                .color(theme.warning)", "                .font(theme.fonts().caption)\n                .color(theme.text_secondary)"),
 ("LAC/provider-icon-is-16", UI, ".size(13.0)", ".size(16.0)"),
 ("LAC/line-owed-after-the-provider-said-yes", AT, "provider.is_none()\n            && self", "provider != Some(false)\n            && self"),
 ("LAC/line-owed-for-a-file-not-stored", AT, ".any(|item| matches!(item.stage, Stage::Done(_)))", ".any(|_| true)"),
 ("LAC/too-large-in-the-old-words", AT, 'format!("{}, quá {}", size_text_up(size), size_text(max))', 'format!("Quá lớn ({} > {})", size_text_up(size), size_text(max))'),
 ("LAC/reason-starts-lowercase", AT, 'std::io::ErrorKind::NotFound => "Không tìm thấy tệp",', 'std::io::ErrorKind::NotFound => "không tìm thấy tệp",'),
 ("LAC/sent-cards-too-close-to-the-words", CV, "const SENT_FILES_GAP: f32 = 6.0;", "const SENT_FILES_GAP: f32 = 8.0;"),
 ("LAC/sent-cards-4-apart", CV, "        .gap(space::SM)\n        .flex_wrap();\n    for (i, file)", "        .gap(space::XS)\n        .flex_wrap();\n    for (i, file)"),

 # Lô 22 (no child threads in the UI, the Leader row, the group's date): run with the prefix L22
 ("L22/no-leader-row", RW, "grouped.splice(0..0, [Row::Opening, Row::Leader]);", "grouped.splice(0..0, [Row::Opening]);"),
 ("L22/leader-before-the-opening-event", RW, "grouped.splice(0..0, [Row::Opening, Row::Leader]);", "grouped.splice(0..0, [Row::Leader, Row::Opening]);"),
 ("L22/leader-only-in-an-empty-thread", RW, "grouped.splice(0..0, [Row::Opening, Row::Leader]);", "grouped.splice(0..0, [Row::Opening]);\n        if chat.runs.is_empty() {\n            grouped.insert(1, Row::Leader);\n        }"),
 ("L22/leader-12-under-the-opening-event", CV, "Some(Row::Opening) => (space::XS / 2.0, space::SM),", "Some(Row::Opening) => (space::XS / 2.0, space::MD),"),
 ("L22/leader-name-not-bold", HD2, "child(text(name).font(f.name.lh(20.0)).color(theme.text))", "child(text(name).font(f.reading.lh(20.0)).color(theme.text))"),
 ("L22/leader-rest-in-the-strong-ink", HD2, "                        .font(f.reading.lh(20.0))\n                        .color(theme.kit().c.std_text),", "                        .font(f.reading.lh(20.0))\n                        .color(theme.text),"),
 ("L22/leader-row-takes-focus", HD2, "        .key(LEADER)\n        .role(\"status\")", "        .key(LEADER)\n        .focusable(true)\n        .role(\"status\")"),
 ("L22/leader-tile-is-not-the-bots", HD2, ".child(super::bot::avatar(theme))", ".child(emza_design_system::components::Avatar::new(\"X\").size(28.0).view(theme))"),
 ("L22/leader-label-without-the-name", HD2, '.label(format!("{name} nhận thread này"))', '.label("nhận thread này")'),
 ("L22/the-name-is-spelled-in-the-head", HD2, "let name = super::bot::NAME;", 'let name = "Leader";'),
 ("L22/group-dialog-starts-empty", WS, "        let date = (self.today)();\n        self.begin(Dialog::NewGroup, date)", "        self.begin(Dialog::NewGroup, String::new())"),
 ("L22/thread-dialog-starts-with-the-date", WS, "                group: group.to_owned(),\n            },\n            String::new(),", "                group: group.to_owned(),\n            },\n            (self.today)(),"),
 ("L22/date-not-selected", WS, "self.title_edit.set_selection(0, end);", "self.title_edit.set_selection(end, end);"),
 ("L22/thread-con-button-is-back", VW, "        .children(tokens)\n        .child(inspector)\n}", "        .children(tokens)\n        .child(crate::slice_ui::action_button(\"thread-new-child\", \"Thread con\", &icons::CORNER_DOWN_RIGHT, None, p))\n        .child(inspector)\n}"),
 ("L22/feed-row-counts-child-threads", CD, 'count(card.run_count, "reply").unwrap_or_default()', 'count(card.run_count, "reply").into_iter().chain(count(card.child_count, "thread con")).collect::<Vec<_>>().join(" · ")'),
 ("L22/card-name-counts-child-threads", CD, 'parts.extend(count(card.run_count, "reply"));', 'parts.extend(count(card.run_count, "reply"));\n    parts.extend(count(card.child_count, "thread con"));'),
 ("L22/head-line-counts-child-threads", HD2, "    line_of(place, card.run_count, card.last_activity_at.as_deref(), now)\n}", "    line_of(place, card.run_count, card.last_activity_at.as_deref(), now) + &format!(\" · {} thread con\", card.child_count.unwrap_or(0))\n}"),
]

def sh(cmd, cwd, env=None, check=True):
    return subprocess.run(cmd, cwd=cwd, env=env, text=True, capture_output=True, check=check)

def main():
    only = sys.argv[1] if len(sys.argv) > 1 else ""
    if WT.exists():
        sh(["git", "worktree", "remove", "--force", str(WT)], ROOT, check=False)
    sh(["git", "worktree", "add", "--detach", str(WT), "HEAD"], ROOT)
    env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")))
    log = [f"# mutate.py, ids {only or 'L15'}* (on {HEAD})"]
    caught = ran = 0
    for mid, rel, old, new in M:
        if only and not mid.startswith(only):
            continue
        path = WT / rel
        src = path.read_text()
        n = src.count(old)
        if n != 1:
            log.append(f"{mid}: MUTATION DOES NOT APPLY ({n} matches)")
            print(log[-1], flush=True)
            continue
        ran += 1
        path.write_text(src.replace(old, new, 1))
        try:
            r = subprocess.run(["cargo", "test", "-p", "emza-desktop", "-p", "emza-design-system", "--offline", "--no-fail-fast"],
                               cwd=WT, env=env, text=True, capture_output=True, timeout=600)
            out = r.stdout + r.stderr
        except subprocess.TimeoutExpired as e:
            # A mutant that hangs a test is a failure of that test (the run is cut at 10 minutes).
            path.write_text(src)
            log.append(f"{mid}: CAUGHT (a test hangs: cut after 10 min)")
            caught += 1
            print(log[-1], flush=True)
            subprocess.run(["pkill", "-f", str(WT)], check=False)
            continue
        path.write_text(src)
        failed = [l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
        if "error[E" in out or "could not compile" in out:
            log.append(f"{mid}: DOES NOT COMPILE exit={r.returncode}")
        elif r.returncode != 0 and failed:
            caught += 1
            log.append(f"{mid}: CAUGHT (test red) exit={r.returncode} first={failed[0]} total_red={len(failed)}")
        elif r.returncode != 0:
            log.append(f"{mid}: red but no test named (exit={r.returncode})")
        else:
            log.append(f"{mid}: SURVIVED exit=0")
        print(log[-1], flush=True)
    log += ["", f"# result: {caught}/{ran} caught"]
    # Lô 14.2's mutants have their own evidence directory (and a fresh log).
    out_path = (ROOT / ("docs/delivery/runs/M2/evidence/project-ui" if only.startswith("L142") else "docs/delivery/runs/M2/evidence/rename-ui" if only.startswith("L143") else "docs/delivery/runs/M2/evidence/composer-polish" if only.startswith("L16") else "docs/delivery/runs/M2/evidence/opencode-theme" if only.startswith("L19") else "docs/delivery/runs/M2/evidence/slack-thread" if only.startswith("L20") else "docs/delivery/runs/M2/evidence/demo-parity" if only.startswith("L17") else "docs/delivery/runs/M2/evidence/code-copy-corner" if only.startswith("LCC") else "docs/delivery/runs/M2/evidence/no-child-threads" if only.startswith("L22") else "docs/delivery/runs/M2/evidence/attachment-cards" if only.startswith("LAC") else "docs/delivery/runs/M2/evidence/thread-form" if only.startswith("L21") else "docs/delivery/runs/M2/evidence/attachments-ui" if only.startswith("L18") else "docs/delivery/runs/M2/evidence/shell-native")) / "mutation.log"
    if only and only not in ("L142", "L143", "L15", "L16", "L19", "L20", "L17", "L21", "L18", "LCC", "L22", "LAC") and out_path.exists():
        out_path.write_text(out_path.read_text().rstrip("\n") + "\n\n# re-run of " + only + "*\n" + "\n".join(log) + "\n")
    else:
        out_path.write_text("\n".join(log) + "\n")
    sh(["git", "worktree", "remove", "--force", str(WT)], ROOT, check=False)
    for rel in {m[1] for m in M}:
        (ROOT / rel).touch()

main()
