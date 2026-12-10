use std::time::Duration;

#[derive(Debug)]
enum Outcome { Status(u16), Timeout, Refused }

fn should_retry(o: &Outcome) -> bool {
    match o {
        Outcome::Timeout | Outcome::Refused => true,        // transient network problems
        Outcome::Status(s) => *s == 429 || *s >= 500,       // rate limited or server error
    }
}

fn backoff(attempt: u32) -> Duration {
    Duration::from_millis(200 * 2u64.pow(attempt)).min(Duration::from_secs(5))
}

fn main() {
    for o in [Outcome::Status(200), Outcome::Status(404), Outcome::Status(429), Outcome::Status(503), Outcome::Timeout, Outcome::Refused] {
        println!("{:<14} retry? {}", format!("{o:?}"), should_retry(&o));
    }
    println!("waits: {:?}", (0..6).map(backoff).collect::<Vec<_>>());
}