use std::error::Error;
use std::fs;

fn sum_file(path: &str) -> Result<i64, Box<dyn Error>> {
    let contents = fs::read_to_string(path)?;
    let mut total = 0;
    for line in contents.lines() {
        if let Ok(n) = line.trim().parse::<i64>() {
            total += n;
        }
    }
    Ok(total)
}

fn main() -> Result<(), Box<dyn Error>> {
    fs::write("nums.txt", "10\n20\n\n12\n")?;
    println!("total = {}", sum_file("nums.txt")?);
    fs::remove_file("nums.txt")?;
    Ok(())
}
