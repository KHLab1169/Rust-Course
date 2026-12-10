#[derive(Debug, Clone, Copy, PartialEq)]
enum Verdict { Passed, Failed, Skipped }

#[derive(Debug, PartialEq)]
enum Classification {
    Stable,
    Broken,
    Flaky { pass_rate: u32, flips: usize },
    Regressed { since_run: usize },
    NotEnoughData,
}

fn classify(history: &[Verdict], min_runs: usize) -> Classification {
    let ran: Vec<Verdict> = history.iter().copied().filter(|v| *v != Verdict::Skipped).collect();
    if ran.len() < min_runs {
        return Classification::NotEnoughData;
    }
    let passes = ran.iter().filter(|v| **v == Verdict::Passed).count();
    let flips = ran.windows(2).filter(|w| w[0] != w[1]).count();
    match (passes, flips) {
        (p, _) if p == ran.len() => Classification::Stable,
        (0, _) => Classification::Broken,
        (_, 1) if *ran.last().unwrap() == Verdict::Failed => {
            Classification::Regressed { since_run: ran.iter().position(|v| *v == Verdict::Failed).unwrap() + 1 }
        }
        _ => Classification::Flaky { pass_rate: (100 * passes / ran.len()) as u32, flips },
    }
}

fn main() {
    use Verdict::*;
    let tests: [(&str, &[Verdict]); 6] = [
        ("login::valid_password", &[Passed, Passed, Passed, Passed, Passed, Passed]),
        ("login::wrong_password", &[Passed, Failed, Passed, Passed, Failed, Passed]),
        ("cart::apply_coupon", &[Passed, Passed, Passed, Failed, Failed, Failed]),
        ("search::fuzzy", &[Failed, Failed, Failed, Failed, Failed, Failed]),
        ("sso::okta", &[Skipped, Skipped, Passed, Skipped, Failed, Skipped]),
        ("cart::new_feature", &[Passed, Failed]),
    ];
    for (id, history) in tests {
        println!("{id:24} {:?}", classify(history, 5));
    }
}