/// The code under test.
fn discount(total_cents: u32) -> u32 {
    if total_cents >= 5000 { total_cents / 10 } else { 0 }
}

/// What cargo mutants might try: change >= to >.
fn discount_mutant(total_cents: u32) -> u32 {
    if total_cents > 5000 { total_cents / 10 } else { 0 }
}

fn main() {
    let weak_tests = [(1000, 0), (8000, 800)];
    let strong_tests = [(1000, 0), (8000, 800), (5000, 500)];
    for (label, tests) in [("weak", &weak_tests[..]), ("strong", &strong_tests[..])] {
        let real_ok = tests.iter().all(|&(t, want)| discount(t) == want);
        let mutant_caught = tests.iter().any(|&(t, want)| discount_mutant(t) != want);
        println!("{label}: pass on real code = {real_ok}, mutant caught = {mutant_caught}");
    }
}