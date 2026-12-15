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
        todo!()
    }
}
