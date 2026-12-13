use std::error::Error;
use std::fs;
use std::io;

// Long form: match and return the error to the caller
fn read_name_long(path: &str) -> Result<String, io::Error> {
    let s = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => return Err(e),
    };
    Ok(s.trim().to_string())
}

// Short form: ? does the same thing
fn read_name(path: &str) -> Result<String, io::Error> {
    Ok(fs::read_to_string(path)?.trim().to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    fs::write("name.txt", "Noor\n")?;
    println!("{}", read_name_long("name.txt")?);
    println!("{}", read_name("name.txt")?);
    match read_name("missing.txt") {
        Ok(n) => println!("{n}"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => println!("no such file"),
        Err(e) => return Err(e.into()),
    }
    fs::remove_file("name.txt")?;
    Ok(())
}