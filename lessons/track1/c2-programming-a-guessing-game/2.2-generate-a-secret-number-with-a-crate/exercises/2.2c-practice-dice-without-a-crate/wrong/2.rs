fn next_seed(seed: u64) -> u64 {
    seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

fn roll(seed: u64) -> u64 {
    (next_seed(seed) >> 62) % 6 + 1
}
