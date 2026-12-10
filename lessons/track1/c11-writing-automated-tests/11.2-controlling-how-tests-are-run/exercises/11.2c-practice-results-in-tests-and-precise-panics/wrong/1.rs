pub fn parse_port(text: &str) -> Result<u16, String> {
    let text = text.trim();
    let n: u16 = match text.parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("not a number: {text}")),
    };
    if n == 0 || n > 65535 {
        return Err(format!("port out of range: {n}"));
    }
    Ok(n as u16)
}

pub fn clamp_volume(v: i32) -> u8 {
    assert!(v >= 0, "volume must not be negative");
    v.min(100) as u8
}
