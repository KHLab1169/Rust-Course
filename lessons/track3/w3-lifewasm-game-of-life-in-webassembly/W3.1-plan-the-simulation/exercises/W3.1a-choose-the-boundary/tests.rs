//! Hidden tests for exercise W3.1a, "Choose the boundary".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn grid(width: usize, height: usize, live: &[(usize, usize)]) -> Vec<u8> {
    let mut cells = vec![0; width * height];
    for &(r, c) in live {
        cells[r * width + c] = 1;
    }
    cells
}

/// A blinker
#[test]
fn case_01() {
    let cells = grid(5, 5, &[(2, 1), (2, 2), (2, 3)]);
    assert_eq!(live_neighbours(&cells, 5, 5, 2, 2), 2, "the middle of a line of three");
    assert_eq!(live_neighbours(&cells, 5, 5, 1, 2), 3, "the cell above the middle");
    assert_eq!(live_neighbours(&cells, 5, 5, 2, 1), 1, "the left end of the line");
}

/// A cell doesn't count itself
#[test]
fn case_02() {
    let cells = grid(5, 5, &[(2, 2)]);
    assert_eq!(live_neighbours(&cells, 5, 5, 2, 2), 0, "a lone live cell");
    assert_eq!(live_neighbours(&cells, 5, 5, 1, 1), 1, "the cell diagonally above it");
}

/// A wide grid
#[test]
fn case_03() {
    // 7 wide, 4 high: rows and columns must not be swapped
    let cells = grid(7, 4, &[(1, 4), (1, 5), (2, 5), (1, 6)]);
    assert_eq!(live_neighbours(&cells, 7, 4, 2, 4), 3, "the cell at row 2, column 4");
    assert_eq!(live_neighbours(&cells, 7, 4, 1, 2), 0, "the cell at row 1, column 2");
}

/// Full surroundings
#[test]
fn case_04() {
    let mut cells = vec![1; 25];
    cells[2 * 5 + 2] = 0;
    assert_eq!(live_neighbours(&cells, 5, 5, 2, 2), 8, "a dead cell surrounded by live ones");
}
