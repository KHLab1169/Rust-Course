# Build the universe

Implement a Universe struct with tick, toggle and pattern insertion, test it natively with known patterns (blinker, glider), then add wasm-bindgen exports.

## Idea

The `Universe` type implements the simulation. **`tick`** computes the next generation into a **second buffer** and then swaps them: every cell's next state must be computed from the *current* generation, so updating in place would corrupt neighbours not yet visited. Keeping two buffers and swapping (`std::mem::swap`) avoids allocating a new vector every frame. **`toggle(row, col)`** flips a cell (for mouse clicks), and **`insert(pattern, row, col)`** stamps a known shape, often described in the community's **RLE** format (`bo$2bo$3o!` is a glider: `b` dead, `o` alive, `$` end of row, numbers repeat).

**Test natively** before involving a browser: well-known patterns have exact, documented behaviour. A **blinker** (three in a row) oscillates with period 2; a **block** (2×2) never changes; a **glider** returns to its original shape after 4 generations, shifted one cell diagonally. These tests catch every off-by-one error in neighbour counting and wrap-around.

Then add the **wasm-bindgen layer**: annotate the struct and an `impl` block with `#[wasm_bindgen]`, exposing `new`, `tick`, `toggle`, `width`, `height` and `cells_ptr`. Keeping the logic in plain methods and the annotations thin means `cargo test` keeps working on your machine while `wasm-pack build` produces the browser package.

## How

- Two buffers; compute next from current; `std::mem::swap` after each tick.
- `toggle` and `insert` for interaction and patterns; parse RLE for real patterns.
- Test with still lifes (block), oscillators (blinker) and spaceships (glider).
- Compare a pattern after N generations with a shifted copy.
- Thin `#[wasm_bindgen]` layer over tested methods.

## Common mistakes

**Updating cells in place during a tick.** Neighbours then mix generations. Use a second buffer.

**Allocating a new Vec every tick.** Swap two buffers instead.

**Testing only in the browser.** Known patterns make precise native tests.

## Key points

- Compute into a second buffer and swap each generation.
- Toggle and RLE insertion make the universe interactive.
- Still lifes, oscillators and gliders are exact test oracles.
- A thin wasm-bindgen layer sits on tested methods.
