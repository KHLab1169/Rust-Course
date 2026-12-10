/// Fast: counts set bits with a trick. Oracle: obviously correct, but slow.
fn popcount_fast(mut x: u32) -> u32 {
    let mut n = 0;
    while x != 0 {
        x &= x - 1;
        n += 1;
    }
    n
}

fn popcount_oracle(x: u32) -> u32 {
    (0..32).filter(|i| x >> i & 1 == 1).count() as u32
}

fn main() {
    let mut x: u32 = 1;
    let mut checked = 0;
    for _ in 0..10_000 {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        assert_eq!(popcount_fast(x), popcount_oracle(x), "they disagree on {x:#x}");
        checked += 1;
    }
    for edge in [0, 1, u32::MAX, 0x8000_0000] {
        assert_eq!(popcount_fast(edge), popcount_oracle(edge));
    }
    println!("{checked} random values and 4 edge cases agree");
    println!("popcount(0xFF) = {}", popcount_fast(0xFF));
}