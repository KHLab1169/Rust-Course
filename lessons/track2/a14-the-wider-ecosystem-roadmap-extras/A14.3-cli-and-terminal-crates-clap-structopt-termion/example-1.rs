use std::io::IsTerminal;

#[derive(Debug)]
enum Outcome {
    Found(usize),
    NotFound,
    Usage(&'static str),
}

fn exit_code(o: &Outcome) -> i32 {
    match o {
        Outcome::Found(_) => 0,
        Outcome::NotFound => 1,
        Outcome::Usage(_) => 2,
    }
}

fn paint(text: &str, code: &str, color: bool) -> String {
    if color { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() }
}

fn main() {
    let color = std::io::stdout().is_terminal();
    for o in [Outcome::Found(3), Outcome::NotFound, Outcome::Usage("missing QUERY")] {
        let label = match &o {
            Outcome::Found(n) => paint(&format!("{n} matches"), "32", color),
            Outcome::NotFound => paint("no matches", "33", color),
            Outcome::Usage(msg) => paint(msg, "31", color),
        };
        println!("exit {}: {label}", exit_code(&o));
    }
    println!("colour on: {color}");
}