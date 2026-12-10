# Examples for A12.4

## Worked example: A markdown word counter for the browser

wasm-bindgen generates the JavaScript glue that converts strings and objects across the boundary, and wasm-pack builds and packages it for npm or the web. The same functions remain ordinary Rust, so they are unit tested natively. WASM shines for CPU-heavy work in the browser (parsing, image processing, games); for simple DOM manipulation, JavaScript is usually simpler.

## Example 1: The core logic, tested natively before it ever reaches a browser

All the interesting behaviour lives in a plain Rust function, so it's tested with `cargo test` on your machine, quickly and with normal tooling. The WebAssembly part (next example) is only a thin wrapper that converts the result for JavaScript, which keeps the browser-specific code small.

## Example 2: The wasm-bindgen layer and the JavaScript that calls it

`#[wasm_bindgen]` generated the JavaScript glue, so the browser calls `word_stats` like a normal JS function and reads the struct's public fields as properties. The DOM work stays in JavaScript, where it's simplest, while Rust does the analysis. With size-oriented release settings the whole module is around 20 KB.
