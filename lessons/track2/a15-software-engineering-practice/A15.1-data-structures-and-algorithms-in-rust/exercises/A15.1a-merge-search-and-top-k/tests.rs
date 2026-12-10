//! Hidden tests for exercise A15.1a, "Merge, search and top-k".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Merging two sorted slices
#[test]
fn case_01() {
    assert_eq!(merge_sorted(&[1, 4, 9], &[2, 4]), vec![1, 2, 4, 4, 9]);
    assert_eq!(merge_sorted(&[], &[3, 5]), vec![3, 5]);
    assert_eq!(merge_sorted(&[7], &[]), vec![7]);
    assert_eq!(merge_sorted(&[], &[]), Vec::<i32>::new());
    assert_eq!(merge_sorted(&[1, 2, 3], &[10, 20]), vec![1, 2, 3, 10, 20], "the rest of the longer side is appended");
}

/// Finding the first match
#[test]
fn case_02() {
    assert_eq!(first_index(&[1, 3, 5, 7], 5), Some(2));
    assert_eq!(first_index(&[1, 2, 2, 2, 3], 2), Some(1), "with duplicates, the first one");
    assert_eq!(first_index(&[1, 3, 5, 7], 1), Some(0));
    assert_eq!(first_index(&[1, 3, 5, 7], 7), Some(3));
}

/// Missing values
#[test]
fn case_03() {
    assert_eq!(first_index(&[1, 3, 5, 7], 4), None);
    assert_eq!(first_index(&[1, 3, 5, 7], 9), None);
    assert_eq!(first_index(&[1, 3, 5, 7], 0), None);
    assert_eq!(first_index(&[], 1), None);
}

/// Every position in a large slice
#[test]
fn case_04() {
    let items: Vec<i32> = (0..1000).map(|x| x * 2).collect();
    for (i, &x) in items.iter().enumerate() {
        assert_eq!(first_index(&items, x), Some(i));
        assert_eq!(first_index(&items, x + 1), None);
    }
}

/// The k largest, largest first
#[test]
fn case_05() {
    assert_eq!(top_k(&[5, 1, 9, 3, 7], 2), vec![9, 7]);
    assert_eq!(top_k(&[4, 4, 1, 4], 3), vec![4, 4, 4], "duplicates are kept");
    assert_eq!(top_k(&[2, 8], 5), vec![8, 2], "fewer than k items: all of them");
    assert_eq!(top_k(&[2, 8], 0), Vec::<u32>::new());
    assert_eq!(top_k(&[], 3), Vec::<u32>::new());
}

/// top_k uses a heap
#[test]
fn case_06() {
    let src = include_str!("exercise.rs");
    let body = src.split("pub fn top_k").nth(1).unwrap_or("").split("mod grader_tests").next().unwrap_or("");
    assert!(body.contains("BinaryHeap") || body.contains("heap"), "keep a BinaryHeap of at most k items");
}
