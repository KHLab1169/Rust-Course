use std::process::ExitCode;

fn invalid_lines(text: &str) -> Vec<&str> {
    todo!()
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: checkmail FILE");
        return ExitCode::from(2);
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("cannot read {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let bad = invalid_lines(&text);
    for b in &bad {
        eprintln!("invalid: {b}");
    }
    if bad.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) }
}
