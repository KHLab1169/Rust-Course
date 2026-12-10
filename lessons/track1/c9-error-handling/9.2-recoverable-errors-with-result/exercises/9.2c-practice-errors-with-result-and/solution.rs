pub fn parse_line(n: usize, line: &str) -> Result<i64, String> {
    match line.parse() {
        Ok(value) => Ok(value),
        Err(_) => Err(format!("line {n}: '{line}' is not a number")),
    }
}

pub fn sum_lines(text: &str) -> Result<i64, String> {
    let mut total = 0;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += parse_line(i + 1, line)?;
    }
    Ok(total)
}