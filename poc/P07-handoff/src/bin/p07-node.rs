use p07::*;
use std::path::PathBuf;
use std::process::ExitCode;

// p07-node checkpoint <repo> <store> <spec.json>             -> stdout: checkpoint id
// p07-node restore <store> <id> <source> <dest> <target.json> -> stdout: Report JSON
// Exit: 0 ok, 64 usage, 65 data, 78 config, 70 internal. stderr: "E_<CODE>: message".
fn run(a: &[String]) -> Res<()> {
    let arg = |i: usize| {
        a.get(i).ok_or_else(|| {
            Error::Usage("thiếu tham số; dùng: p07-node checkpoint|restore ...".into())
        })
    };
    let read = |p: &String| {
        std::fs::read(p).map_err(|e| Error::Config("input_unreadable", format!("{p}: {e}")))
    };
    match a.get(1).map(String::as_str) {
        Some("checkpoint") if a.len() == 5 => {
            let spec: Spec = serde_json::from_slice(&read(arg(4)?)?)?;
            let store = Store::new(&PathBuf::from(arg(3)?))?;
            println!(
                "{}",
                make_checkpoint(&PathBuf::from(arg(2)?), &store, &spec)?
            );
            Ok(())
        }
        Some("restore") if a.len() == 7 => {
            let t: Target = serde_json::from_slice(&read(arg(6)?)?)?;
            let store = Store::open(&PathBuf::from(arg(2)?))?;
            let r = restore(
                &store,
                arg(3)?,
                &PathBuf::from(arg(4)?),
                &PathBuf::from(arg(5)?),
                &t,
            )?;
            println!("{}", serde_json::to_string(&r)?);
            Ok(())
        }
        _ => Err(Error::Usage("dùng: p07-node checkpoint|restore ...".into())),
    }
}

fn main() -> ExitCode {
    let a: Vec<String> = std::env::args().collect();
    match run(&a) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(e.exit_code())
        }
    }
}
