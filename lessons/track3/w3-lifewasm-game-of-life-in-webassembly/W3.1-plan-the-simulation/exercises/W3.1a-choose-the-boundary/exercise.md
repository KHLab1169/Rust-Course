# Choose the boundary

Decide between a wrapping (toroidal) grid and a fixed border where outside cells are dead, and write down the effect on a glider. Then write the neighbour-count function for your choice on a flat Vec with width and height.

Specification:
- pub fn live_neighbours(cells: &[u8], width: usize, height: usize, row: usize, col: usize) -> u8 counts the live cells (value 1) among the 8 cells around (row, col). Dead cells are 0.
- Cell (row, col) is cells[row * width + col].
- The cell itself is never counted.
- At the edges, follow your choice: wrap round to the other side, or count outside cells as dead. Only cells away from the edges are graded, because both choices agree there.

Examples:
- In a 5 by 5 grid with a horizontal line of three live cells across the middle row, the middle cell has 2 live neighbours and the cell above it has 3.

Edge cases: a live cell with no live cells around it has 0 neighbours.

## Hints

- The index of (row, col) in a flat grid is row * width + col.
- For wrapping, the row above row 0 is height - 1: (row + height - 1) % height.
- Skip the cell itself when counting the 3 by 3 block.

## Explanation

Wrapping lets gliders fly forever, which looks good in a demo, while a fixed border makes them die at the edge. Adding height - 1 instead of subtracting 1 avoids underflow on unsigned indexes, the same trick the official Rust and WebAssembly book uses.
