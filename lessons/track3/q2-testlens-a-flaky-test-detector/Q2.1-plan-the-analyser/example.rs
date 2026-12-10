// <testsuites>
//   <testsuite name="login" tests="3" failures="1" time="1.42">
//     <testcase classname="login" name="valid_password" time="0.21"/>
//     <testcase classname="login" name="wrong_password" time="0.30">
//       <failure message="expected 401, got 500">...</failure>
//     </testcase>
//     <testcase classname="login" name="sso" time="0.91"><skipped/></testcase>
//   </testsuite>
// </testsuites>

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict { Passed, Failed, Skipped }

#[derive(Debug, Clone)]
pub struct CaseResult {
    pub id: String,          // "classname::name", stable across runs
    pub verdict: Verdict,
    pub seconds: f64,
}

/// A test is flaky if, across runs of the same code, it both passed and failed.
pub fn is_flaky(history: &[Verdict]) -> bool {
    history.contains(&Verdict::Passed) && history.contains(&Verdict::Failed)
}

fn main() {
    use Verdict::*;
    println!("{} {}", is_flaky(&[Passed, Failed, Passed]), is_flaky(&[Failed, Failed]));
    let c = CaseResult { id: "login::sso".into(), verdict: Skipped, seconds: 0.91 };
    println!("{c:?}");
}