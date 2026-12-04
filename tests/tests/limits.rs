//! T07-F01 regression: whatever the runtime admits, the provider host must accept.
#![allow(clippy::expect_used, clippy::panic)]

use emza_runtime::{MAX_TEXT_JSON_BYTES, json_escaped_len};

#[test]
fn json_escaped_len_matches_serde_json() {
    for s in [
        "",
        "abc",
        "\"\\\n\r\t",
        "\u{1}\u{8}\u{c}\u{1f}",
        "é€😀",
        "\u{7f}",
        "a\"b\nc😀\u{2}",
    ] {
        let enc = serde_json::to_string(s).expect("json");
        assert_eq!(json_escaped_len(s), enc.len() - 2, "{s:?}");
    }
}

/// The host command is `{"type":"start","run_id":..,"text":..}`; with a long run id it must stay
/// under the 64 KiB frame for the largest text the runtime admits, for the nastiest alphabets.
#[test]
fn largest_admitted_text_fits_the_host_frame() {
    let run_id = format!("{}:r-{}", "t".repeat(64), "f".repeat(32));
    for unit in ["\"", "\n", "😀", "\u{1}", "a", "\\", "é"] {
        let per = json_escaped_len(unit);
        let n = MAX_TEXT_JSON_BYTES / per;
        let text = unit.repeat(n);
        assert!(json_escaped_len(&text) <= MAX_TEXT_JSON_BYTES);
        let frame = serde_json::to_vec(&serde_json::json!({
            "type": "start", "run_id": run_id, "text": text
        }))
        .expect("json");
        assert!(
            frame.len() < 64 * 1024,
            "{unit:?}: frame {} bytes",
            frame.len()
        );
    }
}
