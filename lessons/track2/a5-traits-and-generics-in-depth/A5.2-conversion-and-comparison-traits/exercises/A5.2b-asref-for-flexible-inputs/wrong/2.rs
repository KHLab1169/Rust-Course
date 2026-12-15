use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn count_lines<P: AsRef<Path>>(path: P) -> io::Result<usize> {
    Ok(fs::read_to_string(path.as_ref()).unwrap_or_default().lines().count())
}

fn main() -> io::Result<()> {
    fs::write("lines.txt", "a\nb\nc\n")?;
    let s = String::from("lines.txt");
    let p = PathBuf::from("lines.txt");
    println!("{} {} {}", count_lines("lines.txt")?, count_lines(&s)?, count_lines(&p)?);
    fs::remove_file("lines.txt")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_pathbuf() {
        let p = std::env::temp_dir().join("asref_lines_test.txt");
        std::fs::write(&p, "1\n2\n").unwrap();
        assert_eq!(count_lines(&p).unwrap(), 2);
    }
}
