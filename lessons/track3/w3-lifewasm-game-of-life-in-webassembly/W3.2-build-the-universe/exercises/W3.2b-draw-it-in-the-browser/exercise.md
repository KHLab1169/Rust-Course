# Draw it in the browser

Write index.html and a JavaScript module that loads the package, reads cells from WASM memory each frame, draws them on a canvas, toggles cells on click, and has play, pause and step buttons.

## Hints

- import init, { Universe } from "./pkg/lifewasm.js"; const wasm = await init();
- new Uint8Array(wasm.memory.buffer, u.cells_ptr(), w * h) views the cells without copying.
- Convert a click to a cell with Math.floor(y / size) and Math.floor(x / size).

## Explanation

Creating the Uint8Array view each frame matters, because WASM memory can grow and replace its buffer, which would leave an old view pointing at detached memory.

## Checklist

- Write index.html and a JavaScript module that loads the package, reads cells from WASM memory each frame, draws them on a canvas, toggles cells on click, and has play, pause and step buttons
- You could explain each point out loud to someone else
