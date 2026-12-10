/// Run-length encoding: "aaab" becomes [('a', 3), ('b', 1)].
fn encode(s: &str) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = Vec::new();
    for c in s.chars() {
        match out.last_mut() {
            Some((last, n)) if *last == c => *n += 1,
            _ => out.push((c, 1)),
        }
    }
    out
}

fn decode(runs: &[(char, usize)]) -> String {
    runs.iter().map(|&(c, n)| c.to_string().repeat(n)).collect()
}

/// A tiny seeded generator, so every run tries the same inputs.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn word(&mut self) -> String {
        let len = self.next() % 12;
        (0..len).map(|_| ['a', 'b', 'é'][(self.next() % 3) as usize]).collect()
    }
}

fn main() {
    let mut rng = Lcg(2024);
    let mut checked = 0;
    for _ in 0..1000 {
        let s = rng.word();
        let runs = encode(&s);
        assert_eq!(decode(&runs), s, "round trip failed for {s:?}");
        assert!(runs.windows(2).all(|w| w[0].0 != w[1].0), "neighbouring runs must differ: {runs:?}");
        checked += 1;
    }
    println!("{checked} random inputs: round trip and run properties hold");
    println!("example: {:?} -> {:?}", "aaébb", encode("aaébb"));
}