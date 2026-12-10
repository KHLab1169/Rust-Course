//! Hidden tests for exercise 20.1c, "Practice: Two mutable halves with unsafe".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Halves
#[test]
fn case_01() {
    let mut v = [1, 2, 3, 4, 5];
    let (a, b) = split_at_mut_raw(&mut v, 2);
    assert_eq!((&*a, &*b), (&[1, 2][..], &[3, 4, 5][..]));
}

/// Changes the original
#[test]
fn case_02() {
    let mut v = [1, 2, 3, 4];
    {
        let (a, b) = split_at_mut_raw(&mut v, 1);
        a[0] = 10;
        b[2] = 40;
    }
    assert_eq!(v, [10, 2, 3, 40]);
}

/// Edges
#[test]
fn case_03() {
    let mut v = [1, 2, 3];
    assert_eq!(split_at_mut_raw(&mut v, 0).0.len(), 0);
    assert_eq!(split_at_mut_raw(&mut v, 3).1.len(), 0);
}

/// Out of range
#[test]
#[should_panic(expected = "mid out of range")]
fn case_04() {
    let mut v = [1, 2, 3];
    split_at_mut_raw(&mut v, 4);
}
