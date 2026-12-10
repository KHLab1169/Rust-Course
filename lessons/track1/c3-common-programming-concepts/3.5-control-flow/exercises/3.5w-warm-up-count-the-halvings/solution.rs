fn halvings(n: u32) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n > 1 {
        n /= 2;
        steps += 1;
    }
    steps
}