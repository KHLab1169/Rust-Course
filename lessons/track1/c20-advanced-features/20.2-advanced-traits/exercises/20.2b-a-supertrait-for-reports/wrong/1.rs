use std::fmt;

trait Report: fmt::Display + fmt::Debug {
    fn report(&self) -> String {
        format!("{self:?}\n  details: {self}")
    }
}

#[derive(Debug)]
struct TestRun {
    passed: u32,
    failed: u32,
}

impl fmt::Display for TestRun {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let total = self.passed + self.failed;
        write!(f, "{}/{} passed ({:.0}%)", self.passed, total, self.passed as f64 / total as f64 * 100.0)
    }
}

impl Report for TestRun {}

fn main() {
    println!("{}", TestRun { passed: 47, failed: 3 }.report());
}
