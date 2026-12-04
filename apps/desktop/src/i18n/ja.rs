//! The Japanese catalog: a translation of `vi/` (ADR-0033, decision 2). **Machine translation, not
//! reviewed by a native speaker** (decision 8, Q8): it must not be called reviewed. It holds the Settings
//! screen only until M3-T23; a key missing here is drawn in English, or in Vietnamese when English lacks
//! it too.

use emza_design_system::i18n::Entries;

const SETTINGS: Entries = &[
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
    ("shell.settings.row.motion", "視差効果を減らす"),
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
    ("shell.settings.link.disconnected", "接続が切れました"),
];

pub(super) const CATALOG: &[Entries] = &[SETTINGS];
