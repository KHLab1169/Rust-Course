use std::num::ParseIntError;

pub fn parse_pair(s: &str) -> Result<(i32, i32), ParseIntError> {
    let mut parts = s.split(',');
    let a = match parts.next().unwrap_or("").trim().parse::<i32>() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let b = match parts.next().unwrap_or("").trim().parse::<i32>() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    Ok((a, b))
}

pub fn sum_pairs(lines: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for line in lines {
        let (a, b) = match parse_pair(line) {
            Ok(p) => p,
            Err(e) => return Err(e),
        };
        total += a + b;
    }
    Ok(total)
}
