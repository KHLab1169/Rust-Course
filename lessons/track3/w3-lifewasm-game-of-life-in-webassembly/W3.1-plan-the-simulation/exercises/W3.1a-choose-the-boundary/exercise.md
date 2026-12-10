# Choose the boundary

Decide between a wrapping (toroidal) grid and a fixed border where outside cells are dead, and write down the effect on a glider. Then write the neighbour-count function for your choice on a flat Vec with width and height.

## Hints

- The index of (row, col) in a flat grid is row * width + col.
- For wrapping, the row above row 0 is height - 1: (row + height - 1) % height.
- Skip the cell itself when counting the 3 by 3 block.

## Explanation

Wrapping lets gliders fly forever, which looks good in a demo, while a fixed border makes them die at the edge. Adding height - 1 instead of subtracting 1 avoids underflow on unsigned indexes, the same trick the official Rust and WebAssembly book uses.

## Checklist

- Decide between a wrapping (toroidal) grid and a fixed border where outside cells are dead, and write down the effect on a glider
- Then write the neighbour-count function for your choice on a flat Vec with width and height
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
