//! The Japanese catalog of the components. **Machine translation, not
//! reviewed by a native speaker** (ADR-0033, decision 8).

use super::Entries;

pub(super) const COMPONENTS: Entries = &[
    // Attachment card
    ("ds.attachment.uploading", "アップロード中（{percent}%）"),
    ("ds.attachment.remove", "{name}を削除"),
    // Composer
    ("ds.composer.frame", "メッセージを作成"),
    ("ds.composer.attach", "添付"),
    (
        "ds.composer.attach_soon",
        "このバージョンではまだ利用できません",
    ),
    // Connection banner
    (
        "ds.banner.reconnecting",
        "Runtimeとの接続が切れました。再接続中…",
    ),
    (
        "ds.banner.disconnected",
        "Runtimeに接続できません。実行中の処理は続いている可能性があります。",
    ),
    (
        "ds.banner.runtime_down",
        "ローカルのRuntimeが起動していません。",
    ),
    ("ds.banner.restored", "再接続しました。"),
    (
        "ds.banner.provider_error",
        "プロバイダー {provider} で認証または利用枠に関するエラーが発生しました",
    ),
    ("ds.banner.action.retry_now", "今すぐ再試行"),
    ("ds.banner.action.retry", "再試行"),
    ("ds.banner.action.start", "起動"),
    ("ds.banner.action.open_settings", "設定を開く"),
    // Message bubble
    ("ds.message.you", "あなた"),
    // Run footer
    ("ds.run_footer.tokens_observed", "{value}トークン（実測値）"),
    (
        "ds.run_footer.tokens_estimated",
        "約{value}トークン（推定値）",
    ),
    ("ds.run_footer.tokens_unknown", "トークン数: {unknown}"),
    ("ds.run_footer.steps", "{count}ステップ"),
    ("ds.run_footer.steps_unknown", "ステップ数: …"),
    ("ds.run_footer.details", "実行の詳細: {summary}"),
    // Status bar
    ("ds.status.connected", "接続済み"),
    ("ds.status.reconnecting", "再接続中"),
    ("ds.status.disconnected", "未接続"),
    ("ds.status.unknown", "不明"),
    // Reported and estimated values
    ("ds.unknown.observed", "{value}（実測値）"),
    ("ds.unknown.estimated", "約{value}（推定値）"),
    ("ds.unknown.words", "不明"),
];
