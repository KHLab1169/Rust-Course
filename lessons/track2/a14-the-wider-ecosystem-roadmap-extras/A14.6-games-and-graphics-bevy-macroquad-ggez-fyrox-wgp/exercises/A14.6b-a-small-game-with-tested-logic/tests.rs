//! Hidden tests for exercise A14.6b, "A small game with tested logic".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Collecting at exactly the radius
#[test]
fn case_01() {
    let mut s = State { player: (0.0, 0.0), items: vec![(20.0, 0.0), (50.0, 0.0)], score: 0 };
    update(&mut s, (0.0, 0.0), 0.016);
    assert_eq!(s.score, 1, "score after standing still next to an item 20 units away");
    assert_eq!(s.items, vec![(50.0, 0.0)], "items left");
}

/// Moving
#[test]
fn case_02() {
    let mut s = State { player: (0.0, 0.0), items: vec![], score: 0 };
    update(&mut s, (1.0, 0.0), 0.5);
    assert_eq!(s.player, (75.0, 0.0), "the player after moving right for half a second");
    update(&mut s, (0.0, -1.0), 0.2);
    assert_eq!(s.player, (75.0, -30.0), "the player after moving up for 0.2 seconds");
}

/// Moving onto items
#[test]
fn case_03() {
    let mut s = State { player: (0.0, 0.0), items: vec![(100.0, 0.0), (300.0, 300.0), (160.0, 10.0)], score: 2 };
    update(&mut s, (1.0, 0.0), 1.0);
    assert_eq!(s.player, (150.0, 0.0), "the player after moving right for a second");
    assert_eq!(s.score, 3, "score: only the item at (160, 10) is in reach of (150, 0)");
    assert_eq!(s.items, vec![(100.0, 0.0), (300.0, 300.0)], "items left, in their order");
}

/// Out of reach
#[test]
fn case_04() {
    let mut s = State { player: (0.0, 0.0), items: vec![(15.0, 15.0)], score: 0 };
    update(&mut s, (0.0, 0.0), 0.1);
    assert_eq!(s.score, 0, "an item about 21.2 units away isn't collected");
}
