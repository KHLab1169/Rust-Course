# Plan the browser side

List what Rust exports to JavaScript and what JavaScript does, aiming to copy as little data as possible across the boundary each frame.

## Hints

- JavaScript can read WASM memory directly through a pointer to the cells buffer.
- Rust owns the simulation; JS owns the canvas, timing and mouse clicks.
- Copying the whole grid every frame works but scales poorly.

## Explanation

Reading cells straight from WASM memory avoids serialising the grid every frame, which is the main performance lesson of the official tutorial.

## Checklist

- List what Rust exports to JavaScript and what JavaScript does, aiming to copy as little data as possible across the boundary each frame
- You could explain each point out loud to someone else
