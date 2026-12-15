use std::collections::{HashMap, VecDeque};

#[derive(Debug, PartialEq)]
pub struct Alert { pub ip: String, pub failures: usize, pub compromised_suspect: bool }

pub struct Detector { max: usize, window: u64, w: HashMap<String, VecDeque<u64>> }

impl Detector {
    pub fn new(max: usize, window: u64) -> Self {
        Detector { max, window, w: HashMap::new() }
    }
    fn prune(q: &mut VecDeque<u64>, ts: u64, window: u64) {
        while q.front().is_some_and(|&f| ts.saturating_sub(f) >= window) {
            q.pop_front();
        }
    }
    pub fn observe(&mut self, ip: &str, failed: bool, ts: u64) -> Option<Alert> {
        if !failed {
            let mut q = self.w.remove(ip)?;
            Self::prune(&mut q, ts, self.window);
            return (!q.is_empty()).then(|| Alert { ip: ip.into(), failures: q.len(), compromised_suspect: true });
        }
        let q = self.w.entry(ip.into()).or_default();
        q.push_back(ts);
        Self::prune(q, ts, self.window);
        if q.len() >= self.max {
            let n = q.len();
            q.clear();
            return Some(Alert { ip: ip.into(), failures: n, compromised_suspect: false });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn success_after_failures_is_suspicious() {
        let mut d = Detector::new(10, 60);
        d.observe("x", true, 0);
        d.observe("x", true, 3);
        let a = d.observe("x", false, 5).unwrap();
        assert!(a.compromised_suspect);
        assert_eq!(d.observe("y", false, 5), None, "a clean login is not an alert");
    }
}
