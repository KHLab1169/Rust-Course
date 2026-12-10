use anyhow::Result;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("invalid: {0}")]
struct ValidationError(String);

fn check(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(ValidationError("name is empty".into()).into());
    }
    std::fs::metadata(name)?; // may produce an io::Error
    Ok(())
}

fn main() {
    for n in ["", "no-such-file"] {
        let err = check(n).unwrap_err();
        match err.downcast_ref::<ValidationError>() {
            Some(v) => println!("user mistake: {v}"),
            None => println!("system problem: {err}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn downcasts() {
        assert!(check("").unwrap_err().downcast_ref::<ValidationError>().is_some());
        assert!(check("missing.x").unwrap_err().downcast_ref::<ValidationError>().is_none());
    }
}