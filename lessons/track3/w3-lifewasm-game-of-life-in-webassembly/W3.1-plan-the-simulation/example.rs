#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell { Dead = 0, Alive = 1 }

/// The next state of one cell given its current state and live neighbour count.
pub fn next(cell: Cell, live_neighbours: u8) -> Cell {
    match (cell, live_neighbours) {
        (Cell::Alive, n) if n < 2 => Cell::Dead,     // underpopulation
        (Cell::Alive, 2) | (Cell::Alive, 3) => Cell::Alive,
        (Cell::Alive, n) if n > 3 => Cell::Dead,     // overpopulation
        (Cell::Dead, 3) => Cell::Alive,              // reproduction
        (state, _) => state,
    }
}

fn main() {
    for n in 0..=4 {
        println!("alive with {n}: {:?}, dead with {n}: {:?}", next(Cell::Alive, n), next(Cell::Dead, n));
    }
}