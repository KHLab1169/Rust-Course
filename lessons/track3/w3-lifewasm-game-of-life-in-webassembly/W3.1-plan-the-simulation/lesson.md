# Plan the simulation

The rules of the Game of Life, representing the grid as a flat Vec with wrap-around edges, and splitting the work between Rust (simulation) and JavaScript (drawing and input).

## Idea

**lifewasm** runs Conway's **Game of Life** in the browser, with the simulation in Rust compiled to WebAssembly. The rules are tiny: on a grid of cells, each alive or dead, the next generation is computed from each cell's eight neighbours. A live cell with two or three live neighbours survives; a dead cell with exactly three becomes alive; every other cell is dead next turn. Simple rules produce rich behaviour: still lifes, oscillators, gliders that travel across the grid.

Represent the grid as a **flat `Vec<u8>`** of `width × height` cells, indexed by `row * width + col`. A flat buffer is cache-friendly and, crucially, JavaScript can read it **directly from WebAssembly memory** without copying, which is what makes large grids fast. Make the edges **wrap around** (a torus), so a glider leaving the right edge reappears on the left: neighbour coordinates are computed with `(row + height - 1) % height` and similar, avoiding bounds checks and special cases.

Split the work between the languages by strength: **Rust** owns the state and computes generations (`tick`), plus mutations like toggling a cell or inserting a pattern; **JavaScript** draws cells on a `<canvas>`, handles clicks and buttons, and drives the animation with `requestAnimationFrame`. The boundary stays narrow: a few calls per frame and a pointer to the cell buffer.

## How

- Rules: survive with 2 or 3 neighbours; birth with exactly 3; otherwise dead.
- Flat `Vec<u8>`: index `row * width + col`.
- Wrap-around neighbours with modular arithmetic.
- Rust: state, `tick`, `toggle`, patterns. JavaScript: canvas, input, animation loop.
- Expose a pointer to the cells so JS reads them without copying.

## Common mistakes

**A `Vec<Vec<u8>>` grid.** Rows scattered in memory are slower and can't be shared with JS as one view.

**Bounds-checking edges with many `if`s.** Modular arithmetic handles wrap-around uniformly.

**Drawing from Rust through many JS calls.** Let JS read the buffer and draw in one pass.

## Key points

- Three rules produce the whole Game of Life.
- A flat buffer is fast and shareable with JavaScript.
- Wrap-around edges via modular arithmetic.
- Rust simulates; JavaScript draws and handles input.
