//! Every flag this package puts on the `claude` command line exists in the captured `--help`
//! (CLI 2.1.322), like P02. `fixtures/help/` is the only source for flags and the login command.

use emza_providers_claude_code::args::{FLAGS_FORBIDDEN, FLAGS_USED, TurnSpec, build_args};
use std::collections::BTreeSet;

const HELP: &str = include_str!("../fixtures/help/help.txt");
const AUTH_HELP: &str = include_str!("../fixtures/help/auth-help.txt");
const AUTH_STATUS_HELP: &str = include_str!("../fixtures/help/auth-status-help.txt");
const VERSION: &str = include_str!("../fixtures/help/version.txt");

/// Flags of the `Options:` section of `claude --help`: lines that start with two spaces and a dash.
fn help_flags(help: &str) -> BTreeSet<String> {
    let mut flags = BTreeSet::new();
    for line in help.lines().filter(|l| l.starts_with("  -")) {
        for token in line.split_whitespace() {
            let token = token.trim_end_matches(',');
            if token.starts_with('-') {
                flags.insert(token.to_owned());
            } else {
                break;
            }
        }
    }
    flags
}

#[test]
fn the_captured_cli_is_the_pinned_version() {
    assert_eq!(VERSION.trim(), "2.1.322 (Claude Code)");
}

#[test]
fn every_declared_flag_is_in_help() {
    let known = help_flags(HELP);
    for flag in FLAGS_USED {
        assert!(known.contains(*flag), "{flag} is not in claude --help");
    }
}

#[test]
fn every_flag_a_turn_emits_is_declared_and_in_help() {
    let known = help_flags(HELP);
    let declared: BTreeSet<&str> = FLAGS_USED.iter().copied().collect();
    let specs = [
        TurnSpec {
            prompt: "hi",
            model: None,
            resume: None,
        },
        TurnSpec {
            prompt: "hi",
            model: Some("sonnet"),
            resume: None,
        },
        TurnSpec {
            prompt: "hi",
            model: None,
            resume: Some("abc-123"),
        },
        TurnSpec {
            prompt: "hi",
            model: Some("sonnet"),
            resume: Some("abc-123"),
        },
        TurnSpec {
            prompt: "--bare",
            model: None,
            resume: None,
        },
    ];
    for spec in specs {
        let args = build_args(&spec);
        let end = args
            .iter()
            .position(|a| a == "--")
            .expect("end-of-options marker");
        assert_eq!(
            end,
            args.len() - 2,
            "the prompt is the only thing after `--`"
        );
        for arg in args[..end].iter().filter(|a| a.starts_with('-')) {
            assert!(
                declared.contains(arg.as_str()),
                "{arg} emitted but not declared"
            );
            assert!(
                known.contains(arg),
                "{arg} emitted but not in claude --help"
            );
        }
    }
}

#[test]
fn forbidden_flags_exist_in_help_but_are_never_emitted() {
    // `--bare` is real, which is why it is listed: the test proves we chose not to use it.
    let known = help_flags(HELP);
    assert!(known.contains("--bare"));
    for flag in FLAGS_FORBIDDEN {
        assert!(!FLAGS_USED.contains(flag), "{flag}");
    }
}

#[test]
fn stream_json_is_a_documented_output_format() {
    assert!(HELP.contains(r#""stream-json""#));
    assert!(HELP.contains("--include-partial-messages"));
}

#[test]
fn the_real_login_and_status_commands_are_the_captured_ones() {
    // Source of the login text for onboarding (M3-T24): `claude auth login`, run with
    // CLAUDE_CONFIG_DIR pointing at the account profile. `auth status` has `--json` and `--text`.
    assert!(AUTH_HELP.contains("login [options]"));
    assert!(AUTH_HELP.contains("status [options]"));
    assert!(AUTH_STATUS_HELP.contains("--json"));
}
