//! Hidden tests for exercise A10.2a, "Properties for a sort".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn sorted(input: &[i32]) -> Vec<i32> {
    let mut v = input.to_vec();
    my_sort(&mut v);
    v
}

/// Small lists
#[test]
fn case_01() {
    for input in [&[][..], &[7], &[2, 1], &[5, -2, 9, 5, 0], &[3, 2, 1], &[1, 2, 3], &[4, 4, 4], &[i32::MAX, 0, i32::MIN]] {
        let mut expected = input.to_vec();
        expected.sort();
        assert_eq!(sorted(input), expected, "my_sort of {input:?}");
    }
}

/// Like the standard sort
#[test]
fn case_02() {
    let mut state: u32 = 1;
    for length in 0..120 {
        let input: Vec<i32> = (0..length)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 16) as i32 % 50 - 25
            })
            .collect();
        let mut expected = input.clone();
        expected.sort();
        assert_eq!(sorted(&input), expected, "my_sort of {input:?}");
    }
}

/// Your own sort
// forbid: [["fn\\s+my_sort\\b(?:(?!\\n\\})[\\s\\S])*?\\.\\s*sort\\w*\\s*\\(", "a call to the standard sort inside my_sort (write the insertion sort yourself)"], ["\\btodo!", "the todo!() in my_sort"]]
