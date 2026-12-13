// Sample lines from /var/log/auth.log (OpenSSH):
// Nov  4 06:12:01 web sshd[1201]: Failed password for root from 203.0.113.9 port 51234 ssh2
// Nov  4 06:12:03 web sshd[1203]: Failed password for invalid user admin from 203.0.113.9 port 51240 ssh2
// Nov  4 06:13:10 web sshd[1210]: Accepted publickey for noor from 198.51.100.7 port 50111 ssh2

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Failed { ip: String, user: String, ts: u64 },
    Accepted { ip: String, user: String, ts: u64 },
}

/// Alert when an IP fails at least `max_failures` times within `window_secs`.
#[derive(Debug, Clone, Copy)]
pub struct Rule { pub max_failures: usize, pub window_secs: u64 }

fn main() {
    let rule = Rule { max_failures: 5, window_secs: 60 };
    let e = Event::Failed { ip: "203.0.113.9".into(), user: "root".into(), ts: 1_793_000_000 };
    println!("{rule:?}\n{e:?}");
}