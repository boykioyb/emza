//! Usage: `emza-providers-claude-code [--claude-bin /abs/path/to/claude] [--models id1,id2]`
//! (or `EMZA_CLAUDE_BIN`, `EMZA_CLAUDE_MODELS`). Exit codes: 0 ok / 64 bad arguments / 70 internal.
//!
//! stdin: `HostCommand` JSON lines. stdout: `Hello`, then `ProviderEvent` JSON lines.
//! The account profile comes from `CLAUDE_CONFIG_DIR`, injected by the host (ADR-0031).

use emza_providers_claude_code::config::Config;
use emza_providers_claude_code::runner::serve;
use std::io::BufReader;
use std::process::ExitCode;

fn main() -> ExitCode {
    let config = match Config::parse(std::env::args().skip(1), |name| std::env::var(name).ok()) {
        Ok(config) => config,
        Err(reason) => {
            eprintln!("E_USAGE: {reason}");
            return ExitCode::from(64);
        }
    };
    match serve(
        config,
        BufReader::new(std::io::stdin()),
        std::io::stdout().lock(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("E_INTERNAL: {e}");
            ExitCode::from(70)
        }
    }
}
