fn collatz_steps(n: u64) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 1 { 3 * n - 1 } else { n / 2 };
        steps += 1;
    }
    steps
}
