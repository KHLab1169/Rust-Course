use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq)]
struct ValidationError(String);

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid: {}", self.0)
    }
}

impl Error for ValidationError {}

fn check(name: &str) -> Result<(), Box<dyn Error>> {
    todo!()
}

fn describe(err: &(dyn Error + 'static)) -> String {
    todo!()
}

fn main() {
    for name in ["", "no-such-file"] {
        if let Err(e) = check(name) {
            println!("{}", describe(e.as_ref()));
        }
    }
}
