# Export it with wasm-bindgen

Add #[wasm_bindgen] to Universe with a constructor that seeds a pseudo-random grid from a seed (no external RNG crate), plus tick, toggle, width, height and cells_ptr. Keep the native tests passing.

Write the Universe here first, without the #[wasm_bindgen] attributes: these are the native tests it has to keep passing. Then, in your own project, add wasm-bindgen and the attributes.

Specification:
- struct Universe and the xorshift generator are written for you. You may use another generator of your own.
- Universe::new(width: u32, height: u32, seed: u32) -> Universe makes width * height cells, each 0 (dead) or 1 (alive), and fills them pseudo-randomly from the seed.
- width(&self) -> u32 and height(&self) -> u32.
- cells_ptr(&self) -> *const u8 points at the first cell. Cell (row, col) is at row * width + col.
- toggle(&mut self, row: u32, col: u32) flips one cell.
- tick(&mut self) moves the whole grid one generation on: a live cell with 2 or 3 live neighbours stays alive, a dead cell with exactly 3 comes alive, and every other cell is dead.
- At the edges, follow the choice you made in W3.1a. Only patterns away from the edges are graded.

Examples:
- Universe::new(16, 16, 42) gives the same cells every time, and a seed of 43 gives different ones.
- A row of three live cells becomes a column of three after one tick.

Edge cases: a seed of 0 must still give a mixed grid; xorshift stays at 0 for ever if it starts there.

## Hints

- A tiny xorshift generator from a u32 seed is enough for a random start.
- cells_ptr returns self.cells.as_ptr().
- Methods called from JavaScript must take and return simple types.

## Explanation

A seeded generator makes demos shareable ("try seed 42") and tests deterministic, and avoids pulling in a random crate that needs extra configuration for WebAssembly. The tests still run natively with cargo test.

## Checklist

- Add #[wasm_bindgen] to Universe with a constructor that seeds a pseudo-random grid from a seed (no external RNG crate), plus tick, toggle, width, height and cells_ptr
- The same seed always gives the same grid
- The exported methods take and return only simple types
- Keep the native tests passing
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
