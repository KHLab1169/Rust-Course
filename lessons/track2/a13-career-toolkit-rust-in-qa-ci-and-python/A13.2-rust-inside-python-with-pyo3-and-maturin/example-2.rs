#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    BadLine { number: usize, text: String },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ParseError::Empty => write!(f, "the log is empty"),
            ParseError::BadLine { number, text } => write!(f, "line {number}: can't read {text:?}"),
        }
    }
}

pub fn durations(log: &str) -> Result<Vec<f64>, ParseError> {
    if log.trim().is_empty() {
        return Err(ParseError::Empty);
    }
    log.lines()
        .enumerate()
        .map(|(i, l)| {
            l.trim_end_matches('s').parse().map_err(|_| ParseError::BadLine { number: i + 1, text: l.to_string() })
        })
        .collect()
}

fn main() {
    println!("{:?}", durations("1.5s\n0.25s"));
    match durations("1.5s\nslow") {
        Ok(v) => println!("{v:?}"),
        Err(e) => println!("error: {e}"),
    }
}