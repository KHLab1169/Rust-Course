pub fn parse_line(line: &str) -> Result<(String, i32), String> {
    let Some((key, value)) = line.split_once('=') else {
        return Err(String::from("missing ="));
    };
    let key = key.trim();
    if key.is_empty() {
        return Err(String::from("empty key"));
    }
    let value = value.trim();
    match value.parse::<i32>() {
        Ok(n) => Ok((key.to_string(), n)),
        Err(_) => Err(format!("bad number: {value}")),
    }
}

pub fn total(lines: &[&str]) -> Result<i32, String> {
    let mut sum = 0;
    for line in lines {
        let (_, n) = parse_line(line)?;
        sum += n;
    }
    Ok(sum)
}