/// Counts how many byte comparisons each strategy performs: a stand-in for time.
fn early_exit_steps(a: &[u8], b: &[u8]) -> usize {
    let mut steps = 0;
    for (x, y) in a.iter().zip(b) {
        steps += 1;
        if x != y {
            break;
        }
    }
    steps
}

fn constant_time_steps(a: &[u8], b: &[u8]) -> usize {
    let mut diff = 0u8;
    let mut steps = 0;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
        steps += 1;
    }
    let _ = diff;
    steps
}

fn main() {
    let secret = b"s3cr3t-token";
    for guess in [&b"x3cr3t-token"[..], b"s3cr9t-token", b"s3cr3t-tokex"] {
        println!(
            "{:<14} early exit: {:>2} steps, constant time: {:>2} steps",
            String::from_utf8_lossy(guess),
            early_exit_steps(secret, guess),
            constant_time_steps(secret, guess)
        );
    }
}