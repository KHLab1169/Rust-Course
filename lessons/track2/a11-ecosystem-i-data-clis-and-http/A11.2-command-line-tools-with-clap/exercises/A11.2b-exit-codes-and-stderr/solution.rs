use std::process::ExitCode;

fn invalid_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter(|l| !(l.contains('@') && l.split('@').nth(1).is_some_and(|d| d.contains('.'))))
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_invalid() {
        assert_eq!(invalid_lines("a@b.com\nnope\nx@y\n\n"), vec!["nope", "x@y"]);
    }
}