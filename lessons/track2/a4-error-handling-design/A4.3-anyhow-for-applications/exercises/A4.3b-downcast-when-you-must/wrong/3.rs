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
    if name.is_empty() {
        return Err(ValidationError("name is empty".into()).into());
    }
    std::fs::metadata(name).map_err(|e| ValidationError(e.to_string()))?;
    Ok(())
}

fn describe(err: &(dyn Error + 'static)) -> String {
    match err.downcast_ref::<ValidationError>() {
        Some(mistake) => format!("user mistake: {mistake}"),
        None => format!("system problem: {err}"),
    }
}

// In your project, with anyhow, check returns anyhow::Result<()> and its body stays the same.
// In main, downcast_ref is called on the anyhow::Error itself:
//
// let err = check(name).unwrap_err();
// match err.downcast_ref::<ValidationError>() {
//     Some(mistake) => println!("user mistake: {mistake}"),
//     None => println!("system problem: {err}"),
// }

fn main() {
    for name in ["", "no-such-file"] {
        if let Err(e) = check(name) {
            println!("{}", describe(e.as_ref()));
        }
    }
}
