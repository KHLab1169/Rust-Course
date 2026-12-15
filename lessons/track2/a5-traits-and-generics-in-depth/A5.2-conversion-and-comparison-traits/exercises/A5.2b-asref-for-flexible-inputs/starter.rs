use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn count_lines<P: AsRef<Path>>(path: P) -> io::Result<usize> {
    todo!()
}

fn main() -> io::Result<()> {
    fs::write("lines.txt", "a\nb\nc\n")?;
    let s = String::from("lines.txt");
    let p = PathBuf::from("lines.txt");
    println!("{} {} {}", count_lines("lines.txt")?, count_lines(&s)?, count_lines(&p)?);
    fs::remove_file("lines.txt")?;
    Ok(())
}
