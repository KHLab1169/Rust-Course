/// A pretend test that fails when a simulated response takes longer than its fixed timeout.
fn flaky_test(latency_ms: u64) -> bool {
    let fixed_timeout_ms = 200;
    latency_ms <= fixed_timeout_ms
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    /// Latency that is usually around 120 ms, with a slow tail like a busy CI machine.
    fn latency(&mut self) -> u64 {
        let base = 80 + self.next() % 80;
        if self.next() % 10 == 0 { base + 150 } else { base }
    }
}

fn main() {
    let mut rng = Lcg(7);
    let runs = 200;
    let failures = (0..runs).filter(|_| !flaky_test(rng.latency())).count();
    let rate = failures as f64 / runs as f64 * 100.0;
    println!("{failures} of {runs} runs failed ({rate:.1}%)");
    let verdict = match failures {
        0 => "stable",
        f if f == runs => "always failing (a real bug, not flakiness)",
        _ => "FLAKY: passes and fails with the same code",
    };
    println!("verdict: {verdict}");
}