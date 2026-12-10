# Recap: lifewasm: Game of Life in WebAssembly

## Summary

- Keep simulation rules in pure Rust functions and test them natively with known patterns.
- Represent the grid as a flat Vec and wrap edges with modular arithmetic that avoids underflow.
- Export a small API with wasm-bindgen and let JavaScript read cells directly from WASM memory.
- A seeded generator makes demos shareable and tests deterministic.
- Build with wasm-pack, shrink with size-focused profiles, and deploy automatically to GitHub Pages.

## Functions

| Call | What it does |
| --- | --- |
| row * width + col | Index into a flat grid. |
| (row + height - 1) % height | Wrap upwards without underflow. |
| #[wasm_bindgen] impl Universe | Export a type to JavaScript. |
| self.cells.as_ptr() | Hand JavaScript a pointer into WASM memory. |
| new Uint8Array(memory.buffer, ptr, len) | Read WASM memory from JavaScript without copying. |
| wasm-pack build --release --target web | Build the browser package. |

## Next

You have finished all three tracks. Keep your repositories polished, and consider contributing a fix to an open-source Rust crate you used along the way.

## Explore further

- Add a pattern library (glider gun, pulsar) loaded from RLE text files.
- Only redraw cells that changed between generations.

## Repository

lifewasm

## For your CV

- Built lifewasm, Conway's Game of Life in Rust compiled to WebAssembly ([X] KB), rendering [N] cells at 60 fps through zero-copy access to WASM memory.
- Set up CI that runs pattern-based tests and deploys the live demo to GitHub Pages on every push.
