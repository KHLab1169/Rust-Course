use std::error::Error;
use std::fs;
use std::io::ErrorKind;

fn read_limit_match(path: &str) -> u32 {
    match fs::read_to_string(path) {
        Ok(text) => match text.trim().parse() {
            Ok(n) => n,
            Err(e) => {
                println!("  bad number in {path}: {e}");
                0
            }
        },
        Err(e) if e.kind() == ErrorKind::NotFound => {
            println!("  {path} not found, using the default");
            100
        }
        Err(e) => panic!("cannot read {path}: {e}"),
    }
}

fn read_limit(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;          // io::Error -> Box<dyn Error>
    let limit = text.trim().parse::<u32>()?;       // ParseIntError -> Box<dyn Error>
    Ok(limit)
}

fn main() -> Result<(), Box<dyn Error>> {
    fs::write("good.txt", "250\n")?;
    fs::write("bad.txt", "lots\n")?;
    for path in ["good.txt", "bad.txt", "missing.txt"] {
        println!("match: {path} -> {}", read_limit_match(path));
    }
    for path in ["good.txt", "bad.txt", "missing.txt"] {
        match read_limit(path) {
            Ok(n) => println!("?:     {path} -> {n}"),
            Err(e) => println!("?:     {path} -> error: {e}"),
        }
    }
    let quick = read_limit("missing.txt").unwrap_or(100);
    println!("unwrap_or: {quick}");
    Ok(())
}