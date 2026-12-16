//! Hidden tests for exercise A10.1b, "Deterministic randomness".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

// Repeatable random numbers: the same seed gives the same sequence.
fn seeded(mut state: u64) -> impl FnMut(usize) -> usize {
    move |k| {
        assert!(k > 0, "below(0) was called, but there is no number from 0 up to -1");
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) as usize) % k
    }
}

const NAMES: [&str; 5] = ["ana", "bo", "cy", "dee", "eli"];

/// The right number, with no repeats
#[test]
fn case_01() {
    for seed in 0..200 {
        for n in 1..=5 {
            let winners = pick_with(&NAMES, n, &mut seeded(seed));
            assert_eq!(winners.len(), n, "the number of winners for n = {n}");
            let different: std::collections::HashSet<&String> = winners.iter().collect();
            assert!(different.len() == n, "nobody should win twice, but the winners for n = {n} were {winners:?}");
            assert!(winners.iter().all(|w| NAMES.contains(&w.as_str())), "every winner should come from the list, but the winners were {winners:?}");
        }
    }
}

/// More winners than names
#[test]
fn case_02() {
    let mut all = pick_with(&NAMES, 9, &mut seeded(1));
    all.sort();
    assert_eq!(all, NAMES, "the sorted winners when n is 9 and there are 5 names");
    assert!(pick_with(&NAMES, 0, &mut seeded(1)).is_empty(), "n = 0 should give no winners");
    assert!(pick_with(&[], 3, &mut seeded(1)).is_empty(), "no names should give no winners");
}

/// Repeatable
#[test]
fn case_03() {
    for seed in 0..20 {
        let (a, b) = (pick_with(&NAMES, 3, &mut seeded(seed)), pick_with(&NAMES, 3, &mut seeded(seed)));
        assert_eq!(a, b, "two runs with the same random numbers");
    }
}

/// Everyone can win
#[test]
fn case_04() {
    for name in NAMES {
        let wins = (0..400).filter(|seed| pick_with(&NAMES, 2, &mut seeded(*seed)).contains(&name.to_string())).count();
        assert!(wins > 0, "{name} never won in 400 draws of 2 winners: use below to choose");
        assert!(wins < 400, "{name} won all 400 draws of 2 winners: use below to choose");
    }
}
