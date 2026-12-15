use std::fmt;

trait Report: fmt::Display + fmt::Debug {
    fn report(&self) -> String {
        todo!()
    }
}

#[derive(Debug)]
struct TestRun {
    passed: u32,
    failed: u32,
}

impl fmt::Display for TestRun {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

impl Report for TestRun {}

fn main() {
    println!("{}", TestRun { passed: 47, failed: 3 }.report());
}
