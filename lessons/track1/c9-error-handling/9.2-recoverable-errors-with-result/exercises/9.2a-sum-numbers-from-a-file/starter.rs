use std::error::Error;
use std::fs;

fn sum_file(path: &str) -> Result<i64, Box<dyn Error>> {
    todo!()
}

fn main() -> Result<(), Box<dyn Error>> {
    fs::write("nums.txt", "10\n20\n\n12\n")?;
    println!("total = {}", sum_file("nums.txt")?);
    fs::remove_file("nums.txt")?;
    Ok(())
}
