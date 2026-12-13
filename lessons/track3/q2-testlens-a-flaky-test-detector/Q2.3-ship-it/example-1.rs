use std::collections::HashSet;

#[derive(Debug, PartialEq)]
enum Finding { Flaky(u32), Regressed, Stable }

fn parse_allow_list(text: &str) -> HashSet<String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap().trim())           // allow comments
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

fn gate(results: &[(&str, Finding)], allowed: &HashSet<String>) -> (u8, Vec<String>) {
    let mut report = Vec::new();
    let mut blocking = 0;
    for (id, f) in results {
        match f {
            Finding::Stable => {}
            _ if allowed.contains(*id) => report.push(format!("  known   {id} {f:?}")),
            _ => {
                blocking += 1;
                report.push(format!("  NEW     {id} {f:?}"));
            }
        }
    }
    report.insert(0, format!("{blocking} new problem(s), {} allow-listed", report.len() - blocking));
    (if blocking > 0 { 1 } else { 0 }, report)
}

fn main() {
    let allow = parse_allow_list("# known flaky tests, with tickets\nlogin::sso_redirect   # QA-412 (Noor)\n\ncart::coupon_expiry  # QA-418\n");
    let results = [
        ("login::valid_password", Finding::Stable),
        ("login::sso_redirect", Finding::Flaky(70)),
        ("cart::coupon_expiry", Finding::Flaky(90)),
        ("search::fuzzy_match", Finding::Flaky(55)),
        ("checkout::tax_rounding", Finding::Regressed),
    ];
    let (code, lines) = gate(&results, &allow);
    println!("{}", lines.join("\n"));
    println!("exit code {code}");
    let (code_ok, _) = gate(&results[..3], &allow);
    println!("with only known problems: exit code {code_ok}");
}