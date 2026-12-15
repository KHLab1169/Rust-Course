use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict { Passed, Failed, Skipped }
#[derive(Debug, Clone)]
pub struct CaseResult { pub id: String, pub verdict: Verdict, pub seconds: f64 }

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Class { Stable, Flaky, Broken }

#[derive(Debug)]
pub struct TestStats { pub id: String, pub passes: u32, pub fails: u32, pub avg_seconds: f64, pub class: Class }

impl TestStats {
    pub fn fail_rate(&self) -> f64 {
        let n = self.passes + self.fails;
        if n == 0 { 0.0 } else { self.fails as f64 / n as f64 }
    }
}

pub fn analyse(runs: &[Vec<CaseResult>]) -> Vec<TestStats> {
    todo!()
}
