//! Telemetry helpers for composition roots (apps only; F12 forbids core crates from depending here).
//! M2 slice content: [`Redacted`], so secrets can travel through structs without reaching logs.

use std::fmt;

/// Wraps a value whose `Debug`/`Display` must never print it.
#[derive(Clone, PartialEq, Eq)]
pub struct Redacted<T>(pub T);

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// Masks secrets in free text before it reaches a log line. Conservative, pattern based:
/// `sk-…`/`ghp_…`-style keys, `Bearer <x>`, and values after `token|secret|password|key|authorization`
/// followed by `=` or `:`. It is a safety net; callers still must not log message bodies.
pub fn redact(input: &str) -> String {
    const NAMES: [&str; 6] = [
        "token",
        "secret",
        "password",
        "passwd",
        "api_key",
        "authorization",
    ];
    let mut out: Vec<String> = Vec::new();
    let mut mask_next = false;
    for word in input.split(' ') {
        let lower = word.to_ascii_lowercase();
        let secret_prefix = ["sk-", "ghp_", "gho_", "xoxb-", "akia"]
            .iter()
            .any(|p| lower.starts_with(p));
        let kv = word.find(['=', ':']).filter(|i| {
            let k = lower[..*i].trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            NAMES.contains(&k) && word.len() > i + 1
        });
        if mask_next {
            out.push("[redacted]".to_owned());
            mask_next = lower == "bearer"; // "Authorization: Bearer <token>" hides both words
        } else if secret_prefix {
            out.push("[redacted]".to_owned());
        } else if let Some(i) = kv {
            out.push(format!("{}[redacted]", &word[..=i]));
        } else {
            if lower == "bearer"
                || NAMES
                    .iter()
                    .any(|n| lower.trim_end_matches([':', '=']) == *n)
            {
                mask_next = true;
            }
            out.push(word.to_owned());
        }
    }
    out.join(" ")
}

/// Largest number of characters [`redact_text`] keeps; the rest is cut and marked.
pub const REDACT_TEXT_MAX_CHARS: usize = 2048;

/// What a person or a log may see of a path: `…/<last component>`. A path with one component or
/// none (`"x"`, `"/"`, `""`) has nothing to shorten and a name alone is kept as it is.
pub fn short_path(path: &str) -> String {
    let name = path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    if path.contains('/') && !name.is_empty() {
        format!("…/{name}")
    } else {
        name.to_owned()
    }
}

/// What a log may show of an identifier that is not meant to be guessed (an account id): at most
/// the first four characters, then `…`. A short id is shown as `…` alone.
pub fn short_id(id: &str) -> String {
    if id.chars().count() <= 4 {
        "…".to_owned()
    } else {
        format!("{}…", id.chars().take(4).collect::<String>())
    }
}

fn is_env_name(name: &str) -> bool {
    name.len() >= 2
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// One whitespace-free piece of text: `NAME=value` loses its value, an absolute or home path
/// becomes [`short_path`]. Everything else is returned as it is.
fn scrub_word(word: &str) -> String {
    let opener = |c: char| matches!(c, '"' | '\'' | '(' | '[' | '<' | '`');
    let start = word.find(|c: char| !opener(c)).unwrap_or(word.len());
    let (open, body) = word.split_at(start);
    if let Some((name, value)) = body.split_once('=')
        && is_env_name(name)
        && !value.is_empty()
    {
        return format!("{open}{name}=[redacted]");
    }
    let lead = word
        .find(|c: char| !(opener(c) || matches!(c, '=' | ':')))
        .unwrap_or(word.len());
    let (prefix, rest) = word.split_at(lead);
    let looks_like_path =
        rest.starts_with("~/") || (rest.starts_with('/') && rest.matches('/').count() >= 2);
    if !looks_like_path {
        return word.to_owned();
    }
    let end = rest
        .find(['"', '\'', ')', ']', '>', '`', ',', ';'])
        .unwrap_or(rest.len());
    let (path, tail) = rest.split_at(end);
    format!("{prefix}{}{tail}", short_path(path))
}

/// The one redactor for text that may leave the process or reach a log: a provider's stderr, an
/// error message, a path, an id. In order: control characters (a newline cannot forge a second
/// record) become spaces; secrets are masked by [`redact`]; `NAME=value` loses its value; absolute
/// and home paths shrink to [`short_path`]; the result is cut to [`REDACT_TEXT_MAX_CHARS`]. It is a
/// safety net on top of not logging prompts, tool arguments, environments and headers at all.
pub fn redact_text(input: &str) -> String {
    let flat: String = input
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let masked = redact(&flat);
    let mut out = masked
        .split(' ')
        .map(scrub_word)
        .collect::<Vec<_>>()
        .join(" ");
    if out.chars().count() > REDACT_TEXT_MAX_CHARS {
        out = out.chars().take(REDACT_TEXT_MAX_CHARS).collect();
        out.push('…');
    }
    out
}

/// One log line: `<epoch_ms> <LEVEL> <msg> k=v …`, every part redacted, newlines flattened so a
/// value cannot forge a second record. Pure, so it is testable; `emit` writes it to stderr.
pub fn format_line(epoch_ms: u128, level: &str, msg: &str, fields: &[(&str, String)]) -> String {
    let flat = |s: &str| redact_text(s);
    let mut line = format!("{epoch_ms} {level} {}", flat(msg));
    for (k, v) in fields {
        line.push_str(&format!(" {k}={}", flat(v).replace(' ', "_")));
    }
    line
}

/// Writes one redacted line to stderr.
pub fn emit(level: &str, msg: &str, fields: &[(&str, String)]) {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    eprintln!("{}", format_line(ms, level, msg, fields));
}

#[cfg(test)]
mod tests {
    use super::{Redacted, format_line, redact, redact_text, short_id, short_path};

    #[test]
    fn redact_masks_keys_bearer_and_assignments() {
        assert_eq!(redact("key sk-FAKE123 used"), "key [redacted] used");
        assert_eq!(
            redact("Authorization: Bearer abc.def"),
            "Authorization: [redacted] [redacted]"
        );
        assert_eq!(redact("token=abc123 ok"), "token=[redacted] ok");
        assert_eq!(redact("password: hunter2"), "password: [redacted]");
        assert_eq!(redact("nothing to hide"), "nothing to hide");
    }

    #[test]
    fn format_line_cannot_be_forged_with_newlines() {
        let l = format_line(1, "INFO", "hi\nFAKE", &[("k", "a\nb token=zzz".to_owned())]);
        assert_eq!(l.lines().count(), 1, "{l}");
        assert!(!l.contains("zzz"), "{l}");
    }

    #[test]
    fn redacted_never_prints_the_value() {
        let s = Redacted("sk-FAKE-not-a-real-token");
        assert_eq!(format!("{s:?} {s}"), "[redacted] [redacted]");
    }

    #[test]
    fn paths_shrink_to_their_last_component() {
        assert_eq!(
            short_path("/Users/demo/data/accounts/ab12cd/config"),
            "…/config"
        );
        assert_eq!(
            short_path("/Users/demo/data/accounts/ab12cd/config/"),
            "…/config"
        );
        assert_eq!(short_path("config"), "config");
        assert_eq!(short_path("/"), "");
        assert_eq!(short_id("9f8e7d6c5b4a"), "9f8e…");
        assert_eq!(short_id("ab"), "…");
    }

    #[test]
    fn redact_text_hides_paths_env_values_secrets_and_control_characters() {
        let raw = "cannot open /Users/demo/data/accounts/ab12cd/config/auth.json (CLAUDE_CONFIG_DIR=/Users/demo/data/accounts/ab12cd/config) \
                   token=zzz sk-FAKE-1\nFAKE 2026 ERROR";
        let out = redact_text(raw);
        for leak in ["/Users", "/demo", "ab12cd", "zzz", "sk-FAKE", "\n"] {
            assert!(!out.contains(leak), "{leak} in {out}");
        }
        assert!(out.contains("…/auth.json"), "{out}");
        assert!(out.contains("CLAUDE_CONFIG_DIR=[redacted]"), "{out}");
        assert_eq!(
            redact_text("exit status 1: nothing to hide at /api"),
            "exit status 1: nothing to hide at /api"
        );
    }

    #[test]
    fn redact_text_cuts_long_input() {
        let out = redact_text(&"a ".repeat(5000));
        assert!(out.chars().count() <= super::REDACT_TEXT_MAX_CHARS + 1);
        assert!(out.ends_with('…'));
    }
}
