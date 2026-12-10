use std::collections::{HashMap, VecDeque};

pub struct Detector { n: usize, window: u64, recent: HashMap<String, VecDeque<u64>> }

impl Detector {
    pub fn new(n: usize, window: u64) -> Self { Detector { n, window, recent: HashMap::new() } }

    pub fn failed(&mut self, ip: &str, ts: u64) -> bool {
        let q = self.recent.entry(ip.to_string()).or_default();
        q.push_back(ts);
        while q.front().is_some_and(|&t| ts - t >= self.window) { q.pop_front(); }
        q.len() >= self.n
    }

    pub fn accepted(&mut self, ip: &str) { self.recent.remove(ip); }

    pub fn tracked(&self) -> usize { self.recent.len() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_boundary_is_exclusive() {
        let mut d = Detector::new(3, 10);
        assert!(!d.failed("a", 0));
        assert!(!d.failed("a", 5));
        assert!(!d.failed("a", 10), "the event at t=0 is exactly 10 s old and has expired");
        assert!(d.failed("a", 11));
    }

    #[test]
    fn success_resets_history() {
        let mut d = Detector::new(3, 60);
        d.failed("a", 1);
        d.failed("a", 2);
        d.accepted("a");
        assert!(!d.failed("a", 3));
        assert_eq!(d.tracked(), 1);
    }

    #[test]
    fn ips_are_independent_including_ipv6() {
        let mut d = Detector::new(2, 60);
        assert!(!d.failed("2001:db8::1", 1));
        assert!(!d.failed("203.0.113.9", 2));
        assert!(d.failed("2001:db8::1", 3));
    }

    #[test]
    fn slow_attempts_never_alert() {
        let mut d = Detector::new(3, 60);
        assert!((0..20).all(|i| !d.failed("a", i * 31)));
    }
}