pub fn fizz_counts(n: u32) -> (u32, u32, u32) {
    let mut fizz = 0;
    let mut buzz = 0;
    let mut both = 0;
    for i in 1..=n {
        if i % 3 == 0 {
            fizz += 1;
        } else if i % 15 == 0 {
            fizz += 1;
        } else if i % 5 == 0 {
            buzz += 1;
        }
    }
    (fizz, buzz, both)
}
