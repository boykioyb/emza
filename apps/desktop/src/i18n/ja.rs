//! The Japanese catalog: a translation of `en/` (ADR-0033). **Machine translation, not
//! reviewed by a native speaker** (decision 8, Q8).

use emza_design_system::i18n::Entries;

const SHELL: Entries = &[
    // Settings (shell.settings)
    ("shell.settings.title", "設定"),
    ("shell.settings.back", "戻る"),
    ("shell.settings.section.appearance", "外観"),
    ("shell.settings.section.language", "言語"),
    ("shell.settings.section.motion", "モーション"),
    ("shell.settings.section.connection", "接続"),
    ("shell.settings.row.theme", "テーマ"),
    ("shell.settings.row.density", "密度"),
    ("shell.settings.row.contrast", "高コントラスト"),
    ("shell.settings.row.language", "言語"),
    ("shell.settings.row.motion", "画面の動きを減らす"),
    ("shell.settings.row.runtime", "Runtime"),
    ("shell.settings.row.status", "状態"),
    ("shell.settings.theme.auto", "自動"),
    ("shell.settings.theme.light", "ライト"),
    ("shell.settings.theme.dark", "ダーク"),
    ("shell.settings.theme.auto.help", "システムの外観に従う"),
    ("shell.settings.density.comfortable", "ゆったり"),
    ("shell.settings.density.compact", "コンパクト"),
    ("shell.settings.language.auto", "自動"),
    ("shell.settings.language.auto.help", "システムの言語に従う"),
    ("shell.settings.motion.system", "システムに従う"),
    ("shell.settings.motion.system.on", "システムに従う · オン"),
    ("shell.settings.runtime.local", "ローカル"),
    ("shell.settings.runtime.mock", "シミュレーションデータ"),
    ("shell.settings.link.connected", "接続済み"),
    ("shell.settings.link.reconnecting", "再接続中"),
    ("shell.settings.link.disconnected", "未接続"),
    ("shell.settings.section.accounts", "アカウント"),
    ("shell.settings.accounts.row", "アカウント"),
    ("shell.settings.accounts.loading", "読み込み中…"),
    (
        "shell.settings.accounts.empty",
        "アカウントはまだありません",
    ),
    ("shell.settings.accounts.count", "{count}件のアカウント"),
    ("shell.settings.accounts.count.one", "{count}件のアカウント"),
    ("shell.settings.account.status.ready", "準備完了"),
    (
        "shell.settings.account.status.auth_required",
        "サインインが必要です",
    ),
    ("shell.settings.account.status.error", "エラー"),
    ("shell.settings.account.check", "確認"),
    ("shell.settings.account.remove", "削除"),
    ("shell.settings.account.confirm_remove", "削除を確認"),
    ("shell.settings.account.create", "アカウントを追加"),
    ("shell.settings.account.provider", "Provider"),
    ("shell.settings.account.provider.placeholder", "Provider名"),
    ("shell.settings.account.label", "ラベル"),
    (
        "shell.settings.account.label.placeholder",
        "アカウントラベル",
    ),
    ("shell.settings.section.bot", "アシスタント"),
    ("shell.settings.bot.current", "現在のアシスタント"),
    ("shell.settings.bot.none", "アシスタントは未設定です"),
    ("shell.settings.bot.saving", "保存中…"),
    ("shell.settings.bot.name", "アシスタント名"),
    ("shell.settings.bot.name.placeholder", "アシスタント名"),
    ("shell.settings.bot.provider", "Provider"),
    ("shell.settings.bot.provider.placeholder", "Provider名"),
    ("shell.settings.bot.model", "デフォルトモデル"),
    ("shell.settings.bot.model.placeholder", "任意のモデルID"),
    ("shell.settings.bot.no_account", "アカウントなし"),
    ("shell.settings.bot.save", "アシスタントを保存"),
    ("shell.settings.provider.row", "Provider"),
    (
        "shell.settings.provider.empty",
        "Providerパッケージはありません",
    ),
    ("shell.settings.provider.count", "{count}件のパッケージ"),
    ("shell.settings.provider.count.one", "{count}件のパッケージ"),
    ("shell.settings.provider.account_required", "アカウント必須"),
    ("shell.settings.provider.account_optional", "アカウント任意"),
    ("shell.settings.account.checked", "{at} に確認"),
    ("shell.settings.account.models_refresh", "モデルを更新"),
    ("shell.settings.account.models_refreshing", "更新中…"),
    (
        "shell.settings.account.models_empty",
        "モデルは報告されていません",
    ),
    // First-run onboarding (shell.onboarding)
    ("shell.onboarding.title", "初回セットアップ"),
    (
        "shell.onboarding.subtitle",
        "最初のプロジェクトの前に、Providerアカウント接続・モデル選択・アシスタント名を設定します。",
    ),
    ("shell.onboarding.provider", "Provider"),
    ("shell.onboarding.account_label", "アカウントラベル"),
    ("shell.onboarding.create_account", "アカウントを作成"),
    (
        "shell.onboarding.login_intro",
        "このコマンドをTerminalで実行してから、再確認してください:",
    ),
    (
        "shell.onboarding.login_unknown",
        "このProviderのサインインコマンドは不明です。",
    ),
    ("shell.onboarding.check_again", "再確認"),
    ("shell.onboarding.model", "デフォルトモデル"),
    (
        "shell.onboarding.model_hint",
        "報告されたモデルを選ぶか手入力してください。Providerが報告しない限り entitlement は unknown のままです。",
    ),
    ("shell.onboarding.leader_name", "アシスタント名"),
    ("shell.onboarding.finish", "プロジェクトを作成"),
    ("shell.onboarding.working", "処理中…"),
    ("shell.onboarding.project_default", "ソロプロジェクト"),
    ("shell.onboarding.thread_default", "最初の会話"),
    // Header
    ("shell.header.go_to", "{name}に移動"),
    ("shell.header.inspector", "インスペクター"),
    ("shell.header.tokens", "{count}トークン"),
    (
        "shell.header.tokens_total",
        "このスレッドのトークン数（実測値）: {tokens}",
    ),
    // Panes and rail
    ("shell.grip.sidebar", "サイドバーの幅を調整"),
    ("shell.grip.inspector", "インスペクターの幅を調整"),
    ("shell.sidebar.open", "サイドバーを開く"),
    ("shell.sidebar.collapse", "サイドバーを折りたたむ"),
    ("shell.sidebar.close", "サイドバーを閉じる"),
    ("shell.rail.new_thread", "新規スレッド"),
    ("shell.rail.find", "検索"),
    ("shell.rail.settings", "設定"),
    // Main pane
    ("shell.empty.title", "プロジェクトがありません"),
    (
        "shell.empty.hint",
        "プロジェクトを作成して、{bot}ボットを使い始めましょう。",
    ),
    ("shell.empty.create", "プロジェクトを作成"),
    ("shell.main.connecting", "Runtimeに接続中…"),
    ("shell.main.no_data", "表示するデータがありません。"),
    ("shell.main.opening_thread", "スレッドを開いています…"),
    // Command palette
    ("shell.palette.title", "コマンドパレット"),
    ("shell.palette.close", "閉じる"),
    ("shell.palette.new_thread", "新規スレッド"),
    ("shell.palette.open_settings", "設定を開く"),
    ("shell.palette.open_now", "今すぐ開く"),
    ("shell.palette.list_label", "コマンドとスレッド"),
    (
        "shell.palette.empty",
        "該当するコマンドやグループがありません",
    ),
    (
        "shell.palette.placeholder",
        "コマンド名またはスレッド名を入力",
    ),
    ("shell.palette.filter_label", "コマンドとスレッドを絞り込む"),
    // Notifications
    ("shell.toast.copied", "コピーしました"),
    ("shell.toast.copy_failed", "コピーできませんでした"),
    ("shell.toast.region", "通知"),
];

const CHAT: Entries = &[
    // Thread header
    ("chat.head.child_of", "「{title}」の子スレッド"),
    ("chat.head.in_group", "グループ「{title}」内"),
    ("chat.head.no_messages", "メッセージはまだありません"),
    ("chat.head.messages", "メッセージ{count}件"),
    ("chat.head.updated", "{when}に更新"),
    ("chat.head.opening", "あなたがこのスレッドを作成しました"),
    (
        "chat.head.opening_when",
        "{when}にあなたがこのスレッドを作成しました",
    ),
    ("chat.head.leader", "{name}がこのスレッドを担当しました"),
    // Transcript
    ("chat.view.transcript_label", "メッセージ"),
    ("chat.view.jump_latest", "新着メッセージ"),
    (
        "chat.view.retry_unavailable",
        "サンプルデータを開き直せません。",
    ),
    ("chat.view.fixture_note", "シミュレーションデータ"),
    ("chat.view.sent_files_label", "添付ファイル"),
    ("chat.view.reply_loading", "内容を読み込み中…"),
    (
        "chat.view.reply_unloaded",
        "返信の内容はまだ読み込まれていません。",
    ),
    ("chat.view.reply_load", "内容を読み込む"),
    ("chat.view.copy_code", "コードをコピー"),
    (
        "chat.view.truncated",
        "返信が表示上限を超えたため、一部を省略しています。",
    ),
    // Run status and usage
    ("chat.state.status.starting", "開始中…"),
    ("chat.state.status.streaming", "返信中"),
    ("chat.state.status.tool_running", "ツールを実行中"),
    ("chat.state.status.interrupting", "停止中…"),
    ("chat.state.status.stop_unconfirmed", "停止未確認"),
    ("chat.state.status.interrupted", "停止済み"),
    ("chat.state.status.completed", "完了"),
    ("chat.state.status.failed", "エラー"),
    (
        "chat.state.usage.not_reported",
        "プロバイダーから使用量の報告がありません",
    ),
    (
        "chat.state.usage.incomplete",
        "プロバイダーから一部の使用量しか報告されていません",
    ),
    // Tool activity
    ("chat.tools.outcome.ok", "完了"),
    ("chat.tools.outcome.failed", "失敗"),
    ("chat.tools.outcome.running", "実行中"),
    ("chat.tools.outcome.unknown", "結果不明"),
    ("chat.tools.summary.running", "ツールを使用中 · {name}"),
    ("chat.tools.summary.used", "{count}個のツールを使用"),
    ("chat.tools.detail", "{name} · {outcome}"),
    // Reply actions
    ("chat.actions.label", "返信の操作"),
    ("chat.actions.copy", "コピー"),
    ("chat.actions.retry", "再試行"),
    ("chat.actions.inspect", "インスペクターで実行内容を表示"),
    // Composer
    (
        "chat.composer.placeholder.first_in",
        "「{title}」に最初のメッセージを送信…",
    ),
    ("chat.composer.placeholder.first", "最初のメッセージを送信…"),
    ("chat.composer.placeholder.reply", "スレッドに返信…"),
    ("chat.composer.help", "Enterで送信 · Shift+Enterで改行"),
    ("chat.composer.label", "メッセージを入力"),
    (
        "chat.composer.context.reason",
        "このプロバイダーはコンテキスト使用量を報告しません。",
    ),
    (
        "chat.composer.identity",
        "プロバイダー、アカウント、モデル: {identity}",
    ),
    ("chat.composer.context.name", "コンテキスト"),
    (
        "chat.composer.offline",
        "Runtimeに接続されていません。入力は続けられます。再接続すると送信できます。",
    ),
    ("chat.composer.send", "送信"),
    ("chat.composer.why.offline", "Runtimeに接続されていません"),
    ("chat.composer.why.running", "返信中です"),
    (
        "chat.composer.why.empty",
        "送信するメッセージを入力してください",
    ),
    (
        "chat.composer.why.files_only",
        "ファイルに添えるメッセージを入力してください",
    ),
    ("chat.composer.stop", "停止"),
    ("chat.composer.stopping", "停止中…"),
    ("chat.composer.retry_stop", "停止を再試行"),
    (
        "chat.composer.no_stop",
        "プロバイダーは停止操作に対応していません",
    ),
    ("chat.composer.running", "実行中…"),
    // Stop and send dialog
    ("chat.stop_send.title", "返信を停止して送信しますか？"),
    (
        "chat.stop_send.description",
        "生成中の返信を停止し、入力欄のメッセージを送信します。受信済みの内容は残ります。Runtimeで停止を確認できなかった場合は送信されません。",
    ),
    ("chat.stop_send.close", "閉じる"),
    ("chat.stop_send.cancel", "キャンセル"),
    ("chat.stop_send.confirm", "停止して送信"),
    // Composer errors
    (
        "chat.error.too_long",
        "メッセージがRuntimeの送信上限を超えています（{size} KB > {max} KB）。入力内容はそのまま残っています。短くしてから送信してください。",
    ),
    (
        "chat.error.retry_needs_empty",
        "入力中のメッセージを送信するか、入力欄を空にしてから、添付ファイル付きメッセージの送信を再試行してください。",
    ),
    (
        "chat.refuse.stop_unconfirmed",
        "停止を確認できなかったため、メッセージは送信されませんでした。内容は入力欄に残っています。",
    ),
    (
        "chat.refuse.run_failed",
        "返信がエラーで終了したため、メッセージは送信されませんでした。内容は入力欄に残っています。送信するには「送信」を押してください。",
    ),
    (
        "chat.refuse.draft_changed",
        "確認後に入力内容が変わったため、メッセージは送信されませんでした。内容は入力欄に残っています。",
    ),
    (
        "chat.refuse.not_connected",
        "Runtimeに接続されていないため、メッセージは送信されませんでした。内容は入力欄に残っています。",
    ),
    // Runtime requests
    (
        "chat.live.old_daemon",
        "Runtimeはまだグループに対応していません。Runtimeを更新してください。",
    ),
    (
        "chat.live.old_daemon_projects",
        "Runtimeはまだプロジェクトに対応していません。Runtimeを更新してください。",
    ),
    (
        "chat.live.old_daemon_rename",
        "Runtimeはまだプロジェクト名の変更に対応していません。Runtimeを更新してください。",
    ),
    (
        "chat.live.not_connected",
        "Runtimeに接続されていません。接続してからやり直してください。",
    ),
    (
        "chat.live.link_dropped",
        "Runtimeから応答がある前に接続が切れました。もう一度作成する前にフィードを確認してください。",
    ),
    (
        "chat.live.no_answer",
        "Runtimeから応答がありません。もう一度作成する前にフィードを確認してください。",
    ),
    (
        "chat.live.group_title_invalid",
        "グループ名は1〜512バイトで入力し、制御文字は使用しないでください。",
    ),
    (
        "chat.live.list_refused",
        "この方法ではRuntimeが一覧を開く要求を受け付けませんでした。Runtimeを更新してください。",
    ),
    (
        "chat.live.cursor_stale",
        "一覧のこのページは無効になりました。一覧を開き直して読み込んでください。",
    ),
    (
        "chat.live.project_title_invalid",
        "プロジェクト名は1〜512バイトで入力し、制御文字は使用しないでください。",
    ),
    (
        "chat.live.project_gone",
        "このプロジェクトは存在しません。プロジェクト一覧を開き直してください。",
    ),
];

const WORKSPACE: Entries = &[
    // Relative times and dates
    ("workspace.time.ago.now", "たった今"),
    ("workspace.time.ago.minutes", "{count}分前"),
    ("workspace.time.ago.hours", "{count}時間前"),
    ("workspace.time.ago.days", "{count}日前"),
    ("workspace.time.ago_said.minutes", "{count}分前"),
    ("workspace.time.ago_said.hours", "{count}時間前"),
    ("workspace.time.ago_said.days", "{count}日前"),
    ("workspace.time.older", "それ以前"),
    ("workspace.time.yesterday", "昨日"),
    ("workspace.time.today", "今日"),
    ("workspace.time.made.today", "今日の{clock}"),
    ("workspace.time.made.yesterday", "昨日の{clock}"),
    ("workspace.time.made.date", "{date}の{clock}"),
    ("workspace.title.untitled", "（タイトルなし）"),
    // Projects
    ("workspace.project.named", "プロジェクト「{name}」"),
    ("workspace.project.switch", "プロジェクトを切り替え"),
    ("workspace.project.menu", "プロジェクト一覧"),
    ("workspace.project.group_count", "{count}件のグループ"),
    ("workspace.project.new", "新規プロジェクト"),
    ("workspace.project.rename", "プロジェクト名を変更"),
    // Sidebar
    ("workspace.sidebar.list_label", "グループ"),
    ("workspace.sidebar.settings", "設定"),
    ("workspace.sidebar.find", "検索"),
    ("workspace.sidebar.find_label", "グループを検索（⌘K）"),
    ("workspace.sidebar.new_group", "新規グループ"),
    ("workspace.sidebar.stale", "データが最新ではありません"),
    (
        "workspace.sidebar.load_failed",
        "グループを読み込めませんでした。",
    ),
    ("workspace.sidebar.empty", "グループはまだありません。"),
    ("workspace.sidebar.loading", "グループを読み込み中…"),
    ("workspace.sidebar.section", "グループ"),
    ("workspace.sidebar.section_name", "グループ"),
    ("workspace.sidebar.group.threads", "{count}件のスレッド"),
    (
        "workspace.sidebar.group.active",
        "最終アクティビティ: {when}",
    ),
    ("workspace.sidebar.group.unread", "新しい更新があります"),
    // Main pane
    ("workspace.main.empty_title", "グループはまだありません"),
    (
        "workspace.main.empty_hint",
        "グループには同じ話題のスレッドをまとめられます。まずはグループを作成しましょう。",
    ),
    ("workspace.main.create_group", "グループを作成"),
    (
        "workspace.main.pick_group",
        "サイドバーからグループを選択してください。",
    ),
    ("workspace.main.loading", "グループを読み込み中…"),
    // Feed and composer
    (
        "workspace.feed.refresh_failed",
        "更新できませんでした: {note}",
    ),
    ("workspace.feed.new_thread", "新規スレッド"),
    ("workspace.feed.loading", "スレッドを読み込み中…"),
    (
        "workspace.feed.empty",
        "スレッドはまだありません。下の欄にメッセージを入力するか、「新規スレッド」を押してください。",
    ),
    (
        "workspace.feed.list_label",
        "「{title}」のスレッド（{count}件）",
    ),
    (
        "workspace.feed.composer.placeholder",
        "「{title}」でスレッドを開始…",
    ),
    (
        "workspace.feed.composer.label",
        "「{title}」でスレッドを開始",
    ),
    (
        "workspace.feed.composer.help",
        "Enterで送信 · Shift+Enterで改行",
    ),
    (
        "workspace.feed.composer.why.offline",
        "Runtimeに接続されていません",
    ),
    ("workspace.feed.composer.why.creating", "スレッドを作成中"),
    (
        "workspace.feed.composer.why.empty",
        "スレッドを開始するにはメッセージを入力してください",
    ),
    (
        "workspace.feed.composer.why.files_only",
        "スレッドを開始するにはファイルに添えるメッセージを入力してください",
    ),
    ("workspace.feed.composer.send", "スレッドを開始"),
    (
        "workspace.feed.composer.offline",
        "Runtimeに接続されていません。入力は続けられます。再接続すると送信できます。",
    ),
    // Thread cards
    ("workspace.card.reply_count", "返信{count}件"),
    ("workspace.card.created", "{day}に作成"),
    ("workspace.card.active", "最終アクティビティ: {when}"),
    ("workspace.card.answering", "返信中"),
    ("workspace.card.chip.empty", "メッセージはまだありません"),
    ("workspace.card.chip.replies", "返信{count}件"),
    (
        "workspace.card.chip.replies_last",
        "返信{count}件 · 最終更新: {at}",
    ),
    ("workspace.card.chip.last", "最終更新: {at}"),
    ("workspace.card.open_thread", "スレッドを表示"),
    // Dialogs
    ("workspace.dialog.close", "閉じる"),
    ("workspace.dialog.cancel", "キャンセル"),
    (
        "workspace.dialog.bad_title",
        "名前は1〜200文字（512バイト以内）で入力してください。",
    ),
    ("workspace.dialog.busy.rename", "名前を変更中…"),
    ("workspace.dialog.busy.create", "作成中…"),
    (
        "workspace.dialog.create_failed",
        "作成できませんでした。{why}",
    ),
    ("workspace.dialog.new_project.title", "新規プロジェクト"),
    (
        "workspace.dialog.new_project.description",
        "グループはプロジェクトごとに管理されます。",
    ),
    ("workspace.dialog.new_project.label", "プロジェクト名"),
    ("workspace.dialog.new_project.action", "プロジェクトを作成"),
    (
        "workspace.dialog.rename_project.title",
        "プロジェクト名を変更",
    ),
    (
        "workspace.dialog.rename_project.description",
        "新しい名前は、サイドバーとパンくずリストの先頭に表示されます。",
    ),
    ("workspace.dialog.rename_project.label", "プロジェクト名"),
    ("workspace.dialog.rename_project.action", "名前を変更"),
    ("workspace.dialog.new_group.title", "新規グループ"),
    (
        "workspace.dialog.new_group.description",
        "同じ話題のスレッドを1か所にまとめます。たとえば、1日分の作業をまとめられます。グループ名は後から変更できます。",
    ),
    ("workspace.dialog.new_group.label", "グループ名"),
    ("workspace.dialog.new_group.action", "グループを作成"),
    ("workspace.dialog.new_thread.title", "新規スレッド"),
    (
        "workspace.dialog.new_thread.description",
        "1つのスレッドで1つの作業を進めます。タイトルは後から変更できます。",
    ),
    ("workspace.dialog.new_thread.label", "タイトル"),
    ("workspace.dialog.new_thread.action", "スレッドを作成"),
];

const INSPECTOR: Entries = &[
    // Pane, tabs, and run status
    ("inspector.title", "インスペクター"),
    ("inspector.run.title", "実行 {id}"),
    ("inspector.content_label", "インスペクターの内容"),
    ("inspector.close", "インスペクターを閉じる"),
    ("inspector.run.gone", "実行データは利用できなくなりました"),
    ("inspector.run.started", "開始: {started}"),
    ("inspector.run.stale", "接続が切れるまでのデータ"),
    ("inspector.tab.overview", "概要"),
    ("inspector.tab.timeline", "タイムライン"),
    ("inspector.tab.tools", "ツール"),
    ("inspector.tab.raw", "未加工"),
    ("inspector.tab.raw_help", "未加工のイベントデータ"),
    ("inspector.status.loading", "実行データを読み込み中…"),
    ("inspector.status.running", "◐ 実行中"),
    ("inspector.status.completed", "✓ 完了"),
    ("inspector.status.interrupted", "停止済み"),
    ("inspector.status.failed", "⚠ 実行失敗"),
    ("inspector.fixture.bot", "シミュレーション用ボット"),
    (
        "inspector.reply.truncated",
        "返信は最大64 KiBまで表示しています。残りは省略されています。",
    ),
    // Overview
    ("inspector.overview.run_of", "{title} → 実行 {id}"),
    ("inspector.section.timing", "パフォーマンス"),
    ("inspector.section.usage", "使用量"),
    ("inspector.metric.provider_model", "プロバイダー / モデル"),
    ("inspector.metric.queue_wait", "キュー待機時間"),
    ("inspector.metric.ttft", "TTFT"),
    ("inspector.metric.stream_time", "ストリーミング時間"),
    ("inspector.metric.total_time", "合計時間"),
    ("inspector.metric.input_tokens", "入力トークン数"),
    ("inspector.metric.output_tokens", "出力トークン数"),
    ("inspector.metric.cost", "コスト"),
    ("inspector.metric.quota", "利用枠"),
    // Unknown metrics
    (
        "inspector.reason.provider_model",
        "プロバイダーとモデルを報告するイベントがまだありません",
    ),
    (
        "inspector.reason.queue_wait",
        "プロトコルにはまだキューへの登録を通知するイベントがありません",
    ),
    (
        "inspector.reason.no_timestamp",
        "タイムスタンプがありません",
    ),
    (
        "inspector.reason.usage",
        "プロバイダーは使用量の数値を報告しません",
    ),
    (
        "inspector.reason.cost",
        "プロバイダーはコストを報告しません",
    ),
    (
        "inspector.reason.quota",
        "プロバイダーは利用枠を報告しません",
    ),
    // Events
    (
        "inspector.events.dropped",
        "古いイベント{dropped}件を破棄しました。直近の{kept}件のみ保持しています。",
    ),
    ("inspector.events.none", "イベントはまだありません"),
    ("inspector.raw.all", "すべてのイベント"),
    ("inspector.raw.gone", "イベントはバッファから削除されました"),
    (
        "inspector.raw.redacted",
        "{count}個のフィールドをマスク済み",
    ),
    ("inspector.raw.copy_json", "JSONをコピー"),
    // Tools
    ("inspector.tool.running", "実行中"),
    ("inspector.tool.done", "完了"),
    ("inspector.tool.failed", "失敗"),
    ("inspector.tool.duration", "{ms} ms（実測値）"),
    ("inspector.tool.collapse", "折りたたむ"),
    ("inspector.tool.expand", "詳細を表示"),
    (
        "inspector.tool.hidden",
        "ツールの内容は非表示 · {bytes}バイト",
    ),
    ("inspector.tool.none", "ツールはまだ使用されていません"),
];

const ATTACH: Entries = &[
    // Attachment and sending availability
    (
        "attach.reason.unsupported",
        "Runtimeはまだ添付ファイルに対応していません",
    ),
    (
        "attach.reason.unknown",
        "Runtimeが添付ファイルを受け付けるか確認できていません",
    ),
    (
        "attach.reason.provider_no",
        "このプロバイダーは添付ファイルを受け付けません",
    ),
    ("attach.reason.wait_upload", "ファイルをアップロード中"),
    (
        "attach.reason.fix_chips",
        "エラーのあるファイルを削除（✕）してから送信してください",
    ),
    (
        "attach.reason.too_many_files",
        "一度に添付できるファイル数を超えています。ファイル数を減らしてやり直してください",
    ),
    (
        "attach.reason.dialog_failed",
        "ファイル選択画面を開けませんでした。",
    ),
    // Attachment card errors
    ("attach.chip.too_large", "{size}（上限の{max}を超過）"),
    ("attach.chip.over_max", "上限の{max}を超過"),
    (
        "attach.chip.over_count",
        "メッセージ1件あたりの添付ファイル数の上限を超えています",
    ),
    ("attach.chip.not_a_file", "ファイルではありません"),
    ("attach.chip.not_found", "ファイルが見つかりません"),
    ("attach.chip.no_permission", "読み取り権限がありません"),
    ("attach.chip.unreadable", "読み取れませんでした"),
    ("attach.chip.empty_image", "画像が空です"),
    ("attach.chip.empty_file", "ファイルが空です"),
    ("attach.chip.cancelled", "キャンセル済み"),
    ("attach.chip.link_lost", "アップロード中に接続が切れました"),
    (
        "attach.chip.too_large_for_runtime",
        "ファイルサイズが上限を超えています",
    ),
    ("attach.chip.bad_name", "ファイル名が無効です"),
    (
        "attach.chip.too_many_uploads",
        "同時にアップロードできるファイル数を超えています",
    ),
    (
        "attach.chip.checksum",
        "アップロード中にファイルが変更されました",
    ),
    ("attach.chip.upload_failed", "アップロードに失敗しました"),
    // File names and composer
    ("attach.file.fallback_name", "ファイル"),
    ("attach.file.pasted_image", "貼り付けた画像 {time}.png"),
    (
        "attach.composer.provider_maybe",
        "プロバイダーが添付ファイルを読み取れない可能性があります",
    ),
    ("attach.composer.cards_label", "添付ファイル"),
    ("attach.composer.drop_hint", "ファイルをドロップして添付"),
    ("attach.dialog.title", "ファイルを添付"),
];

const ERRORS: Entries = &[
    (
        "error.run.provider_failed",
        "プロバイダーがエラーで終了しました。",
    ),
    ("error.run.timeout", "実行がタイムアウトしました。"),
    (
        "error.run.auth_required",
        "プロバイダーに再度サインインしてください。",
    ),
    (
        "error.run.provider_quota",
        "プロバイダーから利用枠を使い切ったと報告されました。",
    ),
    (
        "error.run.session_not_found",
        "プロバイダーに再開できるセッションがありません。",
    ),
    (
        "error.run.rate_limited",
        "プロバイダーがレート制限中です。再試行時刻は不明です。",
    ),
    (
        "error.run.billing",
        "プロバイダーが請求上の問題を報告しました。",
    ),
    (
        "error.run.network",
        "プロバイダーがサービスに接続できませんでした。",
    ),
    (
        "error.run.cli_unsupported_version",
        "プロバイダー CLI のバージョンはサポートされていません。",
    ),
    ("error.run.cli_exited", "プロバイダー CLI が終了しました。"),
    (
        "error.run.no_leader",
        "このプロジェクトには設定済みのアシスタントがありません。",
    ),
    (
        "error.run.interrupt_unsupported",
        "プロバイダーは停止操作に対応していません。",
    ),
    (
        "error.run.invalid_request",
        "Runtimeがこのリクエストを拒否しました。",
    ),
    (
        "error.run.unsupported",
        "Runtimeはまだこの操作に対応していません。Runtimeを更新してください。",
    ),
    (
        "error.run.queue_full",
        "Runtimeのキューがいっぱいです。しばらくしてから再試行してください。",
    ),
    (
        "error.run.run_busy",
        "Runtimeは処理中です。しばらくしてから再試行してください。",
    ),
    ("error.run.internal", "Runtimeで内部エラーが発生しました。"),
    (
        "error.run.replay_unavailable",
        "この部分の履歴はRuntimeに残っていません。",
    ),
    (
        "error.run.disconnected",
        "実行を確認する前にRuntimeとの接続が切れました。",
    ),
    (
        "error.run.protocol",
        "Runtimeからプロトコルエラーが返されました。",
    ),
    (
        "error.run.run_lost",
        "実行中にデーモンが停止したため、実行の最終状態は不明です。",
    ),
    ("error.run.failed", "実行がエラーで終了しました。"),
    ("error.run.unknown_state", "実行状態を認識できません。"),
    ("error.run.unknown_error", "実行中にエラーが発生しました。"),
    ("error.account.not_found", "アカウントはもう存在しません。"),
    ("error.account.invalid", "アカウント要求が不正です。"),
    (
        "error.account.in_use",
        "このアカウントは設定済みのbotで使用中です。",
    ),
    (
        "error.account.conflict",
        "アカウントが変更されました。再読み込みして再試行してください。",
    ),
    (
        "error.account.unavailable",
        "アカウントは現在利用できません。",
    ),
    (
        "error.bot.not_found",
        "プロジェクトまたはアシスタントが見つかりません。",
    ),
    ("error.bot.invalid", "アシスタント設定が不正です。"),
    (
        "error.bot.account_required",
        "このproviderにはアカウントが必要です。",
    ),
    (
        "error.bot.conflict",
        "アシスタント設定が変更されました。再読み込みして再試行してください。",
    ),
    (
        "error.bot.unavailable",
        "アシスタント設定は現在利用できません。",
    ),
    (
        "error.bot.missing",
        "このプロジェクトにはアシスタントが設定されていません。",
    ),
];

const BANNER: Entries = &[
    ("banner.details", "詳細"),
    (
        "banner.details.text",
        "読み込み済みの履歴は引き続き閲覧できます。Runtimeに再接続すると送信できるようになります。",
    ),
];

pub(super) const CATALOG: &[Entries] = &[SHELL, CHAT, WORKSPACE, INSPECTOR, ATTACH, ERRORS, BANNER];
