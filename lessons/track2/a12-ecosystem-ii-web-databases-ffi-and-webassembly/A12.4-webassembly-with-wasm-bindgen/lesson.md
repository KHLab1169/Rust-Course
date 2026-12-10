# WebAssembly with wasm-bindgen

Compile Rust to WebAssembly, export functions to JavaScript with wasm-bindgen, build and package with wasm-pack, pass strings and numbers across the boundary, and where WASM fits (and where it does not). A short tour of GUI (Tauri), games (Bevy) and embedded (embedded-hal) closes Track 2.

## Idea

**WebAssembly** (WASM) is a compact binary format that browsers (and runtimes like Wasmtime) execute at near-native speed in a sandbox. Rust compiles to it with the `wasm32-unknown-unknown` target, and is one of the best languages for it: no garbage collector, small binaries and a mature toolchain. Typical uses are compute-heavy code in web apps (image and audio processing, parsers, simulations, games), sharing logic between server and browser, and plugin systems.

**wasm-bindgen** bridges Rust and JavaScript: mark functions or structs `#[wasm_bindgen]` and it generates the glue to pass **numbers, strings, arrays and objects** across the boundary (strings are copied, since Rust uses UTF-8 and JavaScript UTF-16). **wasm-pack** builds the crate (`crate-type = ["cdylib", "rlib"]`), runs wasm-bindgen and produces a `pkg/` folder with the `.wasm` file, JavaScript bindings and TypeScript types, ready to import or publish to npm. The `web-sys` and `js-sys` crates expose browser APIs and JavaScript built-ins.

WASM **isn't** a replacement for JavaScript: DOM manipulation is still easier in JS, crossing the boundary has a cost, so pass data in large chunks, and download size matters (optimise with `opt-level = "s"`, `lto = true` and `wasm-opt`). For **desktop GUIs**, Tauri (a web front end with a Rust back end), egui (immediate-mode) and Iced (Elm-style) are popular choices.

## How

- `rustup target add wasm32-unknown-unknown`; `cargo install wasm-pack`.
- `[lib] crate-type = ["cdylib", "rlib"]`; `#[wasm_bindgen] pub fn ...`.
- `wasm-pack build --target web --release` → `pkg/` with .wasm, JS glue and .d.ts.
- Keep logic in plain Rust (testable natively); a thin `#[wasm_bindgen]` layer on top.
- Shrink: `opt-level = "s"`, `lto = true`, `wasm-opt`; pass data in chunks.

## Common mistakes

**Crossing the JS/WASM boundary in tight loops.** Each call and string copy costs; pass data in batches.

**Shipping debug builds.** They're many times larger; build with `--release` and size settings.

**Putting all logic behind `#[wasm_bindgen]`.** Keep a plain Rust core you can test natively.

## Key points

- Rust compiles to WASM for fast, sandboxed code in browsers and runtimes.
- wasm-bindgen generates JS glue; wasm-pack builds a ready-to-use package.
- Keep logic in plain Rust; a thin binding layer on top.
- Mind binary size and boundary costs; Tauri, egui and Iced cover desktop GUIs.
