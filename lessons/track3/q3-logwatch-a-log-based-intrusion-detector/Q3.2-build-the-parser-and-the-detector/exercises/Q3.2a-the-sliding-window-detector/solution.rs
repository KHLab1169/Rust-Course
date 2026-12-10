use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Copy)]
pub struct Rule { pub max_failures: usize, pub window_secs: u64 }

#[derive(Debug, PartialEq)]
pub struct Alert { pub ip: String, pub failures: usize, pub first: u64, pub last: u64 }

pub struct Detector { rule: Rule, windows: HashMap<String, VecDeque<u64>> }

impl Detector {
    pub fn new(rule: Rule) -> Self {
        Detector { rule, windows: HashMap::new() }
    }

    pub fn observe(&mut self, ip: &str, failed: bool, ts: u64) -> Option<Alert> {
        if !failed {
            self.windows.remove(ip);
            return None;
        }
        let q = self.windows.entry(ip.to_string()).or_default();
        q.push_back(ts);
        while let Some(&front) = q.front() {
            if ts.saturating_sub(front) >= self.rule.window_secs { q.pop_front(); } else { break; }
        }
        if q.len() >= self.rule.max_failures {
            let alert = Alert { ip: ip.to_string(), failures: q.len(), first: *q.front().unwrap(), last: ts };
            q.clear();
            return Some(alert);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn det() -> Detector { Detector::new(Rule { max_failures: 3, window_secs: 60 }) }

    #[test]
    fn burst_alerts_once() {
        let mut d = det();
        assert_eq!(d.observe("a", true, 0), None);
        assert_eq!(d.observe("a", true, 10), None);
        assert_eq!(d.observe("a", true, 20), Some(Alert { ip: "a".into(), failures: 3, first: 0, last: 20 }));
        assert_eq!(d.observe("a", true, 21), None, "window was cleared after alerting");
    }

    #[test]
    fn slow_trickle_never_alerts() {
        let mut d = det();
        for t in [0, 70, 140, 210, 280] {
            assert_eq!(d.observe("b", true, t), None);
        }
    }

    #[test]
    fn success_resets() {
        let mut d = det();
        d.observe("c", true, 0);
        d.observe("c", true, 5);
        d.observe("c", false, 6);
        assert_eq!(d.observe("c", true, 7), None);
    }
}