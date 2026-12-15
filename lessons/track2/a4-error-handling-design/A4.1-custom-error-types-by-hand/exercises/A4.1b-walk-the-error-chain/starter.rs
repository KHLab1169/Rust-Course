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
    todo!()
}

fn main() {
    let err = Outer("x1".parse::<u16>().unwrap_err());
    println!("{}", report(&err));
}
