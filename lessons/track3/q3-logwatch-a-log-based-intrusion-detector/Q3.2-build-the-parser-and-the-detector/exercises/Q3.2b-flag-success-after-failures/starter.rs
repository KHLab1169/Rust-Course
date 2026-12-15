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
        todo!()
    }
}
