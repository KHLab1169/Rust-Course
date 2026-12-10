use std::num::ParseIntError;

pub fn parse_pair(s: &str) -> Result<(i32, i32), ParseIntError> {
    let mut parts = s.split(',');
    let a = parts.next().unwrap_or("").trim().parse::<i32>()?;
    let b = parts.next().unwrap_or("").trim().parse::<i32>()?;
    Ok((a, b))
}

pub fn sum_pairs(lines: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for line in lines {
        let (a, b) = parse_pair(line)?;
        total += a + b;
    }
    Ok(total)
}