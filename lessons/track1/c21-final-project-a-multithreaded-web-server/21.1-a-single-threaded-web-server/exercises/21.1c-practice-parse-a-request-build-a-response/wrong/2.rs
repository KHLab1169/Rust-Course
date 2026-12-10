pub fn parse_request_line(line: &str) -> Option<(&str, &str)> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts[..] {
        [method, path, version] if version.starts_with("HTTP/") => Some((method, path)),
        _ => None,
    }
}

pub fn response(status: u16, body: &str) -> String {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "Internal Server Error",
    };
    format!("HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\n\r\n{body}", body.chars().count())
}
