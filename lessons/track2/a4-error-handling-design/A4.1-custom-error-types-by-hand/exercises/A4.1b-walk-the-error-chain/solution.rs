use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct Outer(std::num::ParseIntError);
impl fmt::Display for Outer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid configuration")
    }
}
impl Error for Outer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

fn report(e: &dyn Error) -> String {
    let mut lines = vec![e.to_string()];
    let mut cur = e.source();
    while let Some(s) = cur {
        lines.push(format!("  caused by: {s}"));
        cur = s.source();
    }
    lines.join("\n")
}

fn main() {
    let err = Outer("x1".parse::<u16>().unwrap_err());
    println!("{}", report(&err));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_levels() {
        let r = report(&Outer("z".parse::<u8>().unwrap_err()));
        assert!(r.starts_with("invalid configuration\n  caused by:"));
    }
}