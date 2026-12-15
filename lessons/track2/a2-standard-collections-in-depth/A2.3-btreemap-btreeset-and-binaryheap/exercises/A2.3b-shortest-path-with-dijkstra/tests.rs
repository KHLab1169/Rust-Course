//! Hidden tests for exercise A2.3b, "Shortest path with Dijkstra".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn example() -> Vec<Vec<(usize, u32)>> {
    vec![vec![(1, 4), (2, 1)], vec![(3, 1)], vec![(1, 2), (3, 5)], vec![], vec![]]
}

/// The example graph
#[test]
fn case_01() {
    assert_eq!(dijkstra(&example(), 0), vec![Some(0), Some(3), Some(1), Some(4), None], "dijkstra from node 0");
}

/// From another start
#[test]
fn case_02() {
    assert_eq!(dijkstra(&example(), 2), vec![None, Some(2), Some(0), Some(3), None], "dijkstra from node 2: edges go one way");
}

/// More edges, less weight
#[test]
fn case_03() {
    let g = vec![vec![(1, 10), (2, 1)], vec![], vec![(3, 1)], vec![(1, 1)]];
    assert_eq!(dijkstra(&g, 0), vec![Some(0), Some(3), Some(1), Some(2)], "0 -> 1 costs 10 directly, 3 through 2 and 3");
}

/// A single node
#[test]
fn case_04() {
    assert_eq!(dijkstra(&[vec![]], 0), vec![Some(0)], "dijkstra on one node with no edges");
}
