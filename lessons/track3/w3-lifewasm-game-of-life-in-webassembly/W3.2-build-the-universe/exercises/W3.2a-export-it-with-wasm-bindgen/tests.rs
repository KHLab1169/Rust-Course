//! Hidden tests for exercise W3.2a, "Export it with wasm-bindgen".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

// Reads the cells the way the JavaScript side does: width * height bytes from cells_ptr().
fn cells(universe: &Universe) -> Vec<u8> {
    let length = (universe.width() * universe.height()) as usize;
    let start = universe.cells_ptr();
    assert!(!start.is_null(), "cells_ptr() returned a null pointer");
    unsafe { std::slice::from_raw_parts(start, length) }.to_vec()
}

// A universe with exactly these cells alive, set up with toggle alone.
fn with_alive(width: u32, height: u32, alive: &[(u32, u32)]) -> Universe {
    let mut universe = Universe::new(width, height, 7);
    let before = cells(&universe);
    for row in 0..height {
        for col in 0..width {
            let is_alive = before[(row * width + col) as usize] == 1;
            if is_alive != alive.contains(&(row, col)) {
                universe.toggle(row, col);
            }
        }
    }
    universe
}

fn alive(universe: &Universe) -> Vec<(u32, u32)> {
    let width = universe.width();
    cells(universe).iter().enumerate().filter(|(_, cell)| **cell == 1).map(|(i, _)| (i as u32 / width, i as u32 % width)).collect()
}

/// The size of the grid
#[test]
fn case_01() {
    let universe = Universe::new(12, 5, 42);
    assert_eq!((universe.width(), universe.height()), (12, 5), "width() and height() of Universe::new(12, 5, 42)");
    let all = cells(&universe);
    assert!(all.iter().all(|cell| *cell == 0 || *cell == 1), "every cell should be 0 (dead) or 1 (alive)");
}

/// The same seed gives the same grid
#[test]
fn case_02() {
    let first = cells(&Universe::new(16, 16, 42));
    let second = cells(&Universe::new(16, 16, 42));
    assert_eq!(first, second, "Universe::new(16, 16, 42) twice");
}

/// Different seeds give different grids
#[test]
fn case_03() {
    let grids: Vec<Vec<u8>> = [1, 2, 42, 43].iter().map(|seed| cells(&Universe::new(32, 32, *seed))).collect();
    assert_ne!(grids[0], grids[1], "seeds 1 and 2 should give different 32 by 32 grids");
    assert_ne!(grids[2], grids[3], "seeds 42 and 43 should give different 32 by 32 grids");
}

/// A random start has live and dead cells
#[test]
fn case_04() {
    for seed in [1, 42, 0] {
        let all = cells(&Universe::new(32, 32, seed));
        let living = all.iter().filter(|cell| **cell == 1).count();
        assert!(living > 0 && living < all.len(), "Universe::new(32, 32, {seed}) should have both live and dead cells; {living} of {} are alive", all.len());
    }
}

/// Toggle flips one cell
#[test]
fn case_05() {
    // 7 wide and 4 high, so swapping row and column is noticed
    let mut universe = Universe::new(7, 4, 3);
    let before = cells(&universe);
    universe.toggle(1, 5);
    let after = cells(&universe);
    let changed: Vec<usize> = (0..before.len()).filter(|i| before[*i] != after[*i]).collect();
    assert_eq!(changed, [1 * 7 + 5], "toggle(1, 5) on a grid 7 wide should change cell 1 * 7 + 5 = 12 and no other");
    universe.toggle(1, 5);
    assert_eq!(cells(&universe), before, "toggling the same cell twice should bring the grid back");
}

/// Toggle switches on and off
#[test]
fn case_06() {
    let universe = with_alive(6, 6, &[(2, 3), (4, 1)]);
    assert_eq!(alive(&universe), [(2, 3), (4, 1)], "after toggling every cell that differed, only (2, 3) and (4, 1) should be alive");
}

/// A blinker turns
#[test]
fn case_07() {
    let mut universe = with_alive(8, 8, &[(3, 2), (3, 3), (3, 4)]);
    universe.tick();
    assert_eq!(alive(&universe), [(2, 3), (3, 3), (4, 3)], "a row of three live cells becomes a column of three after one tick");
    universe.tick();
    assert_eq!(alive(&universe), [(3, 2), (3, 3), (3, 4)], "and a row again after a second tick");
}

/// A block stays, a lone cell dies
#[test]
fn case_08() {
    let mut universe = with_alive(9, 7, &[(2, 2), (2, 3), (3, 2), (3, 3), (5, 6)]);
    universe.tick();
    assert_eq!(alive(&universe), [(2, 2), (2, 3), (3, 2), (3, 3)], "a 2 by 2 block survives a tick, and a cell with no live neighbours dies");
}
