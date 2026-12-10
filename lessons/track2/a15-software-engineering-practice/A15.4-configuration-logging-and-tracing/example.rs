use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

struct Logger {
    min: Level,
    lines: Vec<String>,
}

impl Logger {
    fn log(&mut self, level: Level, target: &str, message: &str, fields: &[(&str, String)]) {
        if level < self.min {
            return; // cheap to skip: nothing is formatted
        }
        let mut line = format!("{:<5} {target}: {message}", format!("{level:?}").to_uppercase());
        for (key, value) in fields {
            let _ = write!(line, " {key}={value}");
        }
        self.lines.push(line);
    }
}

fn import(rows: &[&str], log: &mut Logger) -> Vec<u32> {
    let mut good = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        log.log(Level::Debug, "importer", "parsing", &[("row", (n + 1).to_string())]);
        match row.parse() {
            Ok(v) => good.push(v),
            Err(_) => log.log(Level::Warn, "importer", "row skipped", &[("row", (n + 1).to_string()), ("value", format!("{row:?}"))]),
        }
    }
    log.log(Level::Info, "importer", "finished", &[("loaded", good.len().to_string()), ("total", rows.len().to_string())]);
    good
}

fn main() {
    let mut log = Logger { min: Level::Info, lines: Vec::new() };
    println!("{:?}", import(&["4", "x7", "12"], &mut log));
    log.min = Level::Debug;
    import(&["9"], &mut log);
    for line in &log.lines {
        println!("{line}");
    }
}