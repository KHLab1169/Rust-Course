pub fn parse_line(line: &str) -> Result<i64, String> {
    let line = line.trim();
    match line.parse::<i64>() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("'{line}' is not a number")),
    }
}