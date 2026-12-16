use anyhow::{Context, Result};
use std::fs;

// A small stand-in for the anyhow crate, which the checks on this page can't load.
// Leave it as it is. In your project, delete it and run: cargo add anyhow
mod anyhow {
    use std::fmt;

    /// What went wrong, from the newest context to the first cause.
    pub struct Error(Vec<String>);
    pub type Result<T, E = Error> = std::result::Result<T, E>;

    impl<E: std::error::Error> From<E> for Error {
        fn from(e: E) -> Error {
            Error(vec![e.to_string()])
        }
    }
    impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let all = if f.alternate() { self.0.join(": ") } else { self.0[0].clone() };
            write!(f, "{all}")
        }
    }
    impl fmt::Debug for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{self:#}")
        }
    }
    #[allow(dead_code)]
    pub trait Context<T>: Sized {
        fn with_context<C: fmt::Display>(self, message: impl FnOnce() -> C) -> Result<T>;
        fn context(self, message: impl fmt::Display) -> Result<T> {
            self.with_context(|| message)
        }
    }
    impl<T, E: Into<Error>> Context<T> for std::result::Result<T, E> {
        fn with_context<C: fmt::Display>(self, message: impl FnOnce() -> C) -> Result<T> {
            self.map_err(|e| {
                let mut error = e.into();
                error.0.insert(0, message().to_string());
                error
            })
        }
    }
}

fn total_size(manifest: &str) -> Result<u64> {
    let list = fs::read_to_string(manifest).with_context(|| format!("reading manifest {manifest}"))?;
    let mut total = 0;
    for path in list.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Ok(file) = fs::metadata(path) {
            total += file.len();
        }
    }
    Ok(total)
}

fn main() -> Result<()> {
    let folder = std::env::temp_dir();
    let (file, manifest) = (folder.join("a.txt"), folder.join("manifest.txt"));
    fs::write(&file, "hello")?;
    fs::write(&manifest, format!("{}\n", file.display()))?;
    println!("{} bytes", total_size(&manifest.display().to_string())?);
    fs::remove_file(&file)?;
    println!("{:#}", total_size(&manifest.display().to_string()).unwrap_err());
    fs::remove_file(&manifest)?;
    Ok(())
}
