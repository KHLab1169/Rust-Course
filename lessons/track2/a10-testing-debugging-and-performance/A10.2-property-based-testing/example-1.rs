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
    runs.iter().map(|(c, n)| c.to_string().repeat(*n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn round_trip(s in ".{0,40}") {
            prop_assert_eq!(decode(&encode(&s)), s);
        }

        #[test]
        fn neighbouring_runs_differ(s in "[ab]{0,30}") {
            let runs = encode(&s);
            prop_assert!(runs.windows(2).all(|w| w[0].0 != w[1].0));
            prop_assert!(runs.iter().all(|(_, n)| *n > 0));
        }

        #[test]
        fn total_length_preserved(s in "[a-c ]{0,50}") {
            let total: usize = encode(&s).iter().map(|(_, n)| n).sum();
            prop_assert_eq!(total, s.chars().count());
        }
    }

    #[test]
    fn known_example() {
        assert_eq!(encode("aaabcc"), vec![('a', 3), ('b', 1), ('c', 2)]);
    }
}