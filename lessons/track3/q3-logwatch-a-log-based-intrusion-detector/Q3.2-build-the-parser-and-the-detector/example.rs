use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Failed { ip: String, user: String },
    Accepted { ip: String, user: String },
}

static LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"sshd\[\d+\]: (Failed|Accepted) \S+ for (?:invalid user )?(\S+) from (\S+) port").unwrap()
});

pub fn parse(line: &str) -> Option<Event> {
    let c = LINE.captures(line)?;
    let (user, ip) = (c[2].to_string(), c[3].to_string());
    Some(match &c[1] {
        "Failed" => Event::Failed { ip, user },
        _ => Event::Accepted { ip, user },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_lines() {
        let f = "Nov  4 06:12:03 web sshd[1203]: Failed password for invalid user admin from 203.0.113.9 port 51240 ssh2";
        assert_eq!(parse(f), Some(Event::Failed { ip: "203.0.113.9".into(), user: "admin".into() }));
        let a = "Nov  4 06:20:40 web sshd[1401]: Accepted publickey for noor from 198.51.100.7 port 50001 ssh2";
        assert_eq!(parse(a), Some(Event::Accepted { ip: "198.51.100.7".into(), user: "noor".into() }));
        assert_eq!(parse("Nov  4 06:12:30 web CRON[1300]: session opened"), None);
    }
}