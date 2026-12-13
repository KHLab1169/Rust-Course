use regex::Regex;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::LazyLock;

static LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\S+ +\d+ (\d+):(\d+):(\d+) \S+ sshd\[\d+\]: (Failed|Accepted) \S+ for (?:invalid user )?(\S+) from (\S+) port").unwrap()
});

#[derive(Debug)]
enum Event { Failed { ip: String, ts: u64 }, Accepted { ip: String } }

fn parse(line: &str) -> Option<Event> {
    let c = LINE.captures(line)?;
    let ts = c[1].parse::<u64>().ok()? * 3600 + c[2].parse::<u64>().ok()? * 60 + c[3].parse::<u64>().ok()?;
    let ip = c[6].to_string();
    Some(if &c[4] == "Failed" { Event::Failed { ip, ts } } else { Event::Accepted { ip } })
}

struct Detector { n: usize, window: u64, recent: HashMap<String, VecDeque<u64>>, alerting: HashSet<String> }

impl Detector {
    fn feed(&mut self, e: Event) -> Option<String> {
        match e {
            Event::Accepted { ip } => {
                self.recent.remove(&ip);
                self.alerting.remove(&ip);
                None
            }
            Event::Failed { ip, ts } => {
                let q = self.recent.entry(ip.clone()).or_default();
                q.push_back(ts);
                while q.front().is_some_and(|&t| ts - t >= self.window) {
                    q.pop_front();
                }
                if q.len() < self.n {
                    self.alerting.remove(&ip);
                    None
                } else if self.alerting.insert(ip.clone()) {
                    Some(format!("ALERT {ip}: {} failures in {} s", q.len(), ts - q[0]))
                } else {
                    None
                }
            }
        }
    }
}

fn main() {
    let log = "\
Nov  4 06:12:01 web sshd[1]: Failed password for root from 203.0.113.9 port 1 ssh2
Nov  4 06:12:03 web sshd[2]: Failed password for invalid user admin from 203.0.113.9 port 2 ssh2
Nov  4 06:12:04 web CRON[3]: pam_unix(cron:session): session opened for user root
Nov  4 06:12:05 web sshd[4]: Failed password for noor from 198.51.100.7 port 3 ssh2
Nov  4 06:12:06 web sshd[5]: Failed password for invalid user test from 203.0.113.9 port 4 ssh2
Nov  4 06:12:07 web sshd[6]: Accepted password for noor from 198.51.100.7 port 5 ssh2
Nov  4 06:12:09 web sshd[7]: Failed password for invalid user oracle from 203.0.113.9 port 6 ssh2
Nov  4 06:12:12 web sshd[8]: Failed password for root from 203.0.113.9 port 7 ssh2
Nov  4 06:12:15 web sshd[9]: Failed password for root from 203.0.113.9 port 8 ssh2";
    let mut d = Detector { n: 5, window: 60, recent: HashMap::new(), alerting: HashSet::new() };
    let (mut parsed, mut ignored) = (0, 0);
    for line in log.lines() {
        match parse(line) {
            Some(e) => {
                parsed += 1;
                if let Some(alert) = d.feed(e) { println!("{alert}"); }
            }
            None => ignored += 1,
        }
    }
    println!("{parsed} events, {ignored} ignored line; IPs still tracked: {:?}", d.recent.keys().collect::<Vec<_>>());
}