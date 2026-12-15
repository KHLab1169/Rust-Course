fn describe(code: u16) -> String {
    match code {
        200 => "OK".to_string(),
        c @ 201..=299 => format!("success {c}"),
        301 | 302 => "redirect".to_string(),
        300..=399 => "other redirect".to_string(),
        400..=499 => "client error".to_string(),
        404 => "not found".to_string(),
        c @ 500..=599 => format!("server error {c}"),
        _ => "unknown".to_string(),
    }
}

fn main() {
    for c in [200, 204, 302, 307, 404, 418, 503, 999] {
        println!("{c}: {}", describe(c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classes() {
        assert_eq!(describe(204), "success 204");
        assert_eq!(describe(418), "client error");
        assert_eq!(describe(503), "server error 503");
        assert_eq!(describe(42), "unknown");
    }
}
