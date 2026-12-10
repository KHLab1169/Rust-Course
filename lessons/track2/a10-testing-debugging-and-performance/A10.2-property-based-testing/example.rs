pub fn encode(s: &str) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = Vec::new();
    for c in s.chars() {
        match out.last_mut() {
            Some((last, n)) if *last == c => *n += 1,
            _ => out.push((c, 1)),
        }
    }
    out
}

pub fn decode(runs: &[(char, usize)]) -> String {
    runs.iter().map(|&(c, n)| c.to_string().repeat(n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn round_trip(s in ".*") {
            prop_assert_eq!(decode(&encode(&s)), s);
        }

        #[test]
        fn neighbours_differ(s in "[ab]{0,40}") {
            let runs = encode(&s);
            for w in runs.windows(2) {
                prop_assert_ne!(w[0].0, w[1].0);
            }
        }
    }
}