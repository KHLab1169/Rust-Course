# Build and run it in a page

Install wasm-pack, build the reading-time library with --target web, and load it from a minimal index.html with a textarea that updates the reading time as you type. Serve the folder with any static server.

## Hints

- cargo install wasm-pack (or use the installer from the wasm-pack site).
- The pkg folder holds the .wasm file and the generated JavaScript module.
- Browsers refuse to load WASM modules from file://, so serve with python -m http.server.

## Explanation

Any page that loads WebAssembly has to be served over HTTP like this. The Rust code itself did not change at all to run in the browser.

## Checklist

- Install wasm-pack, build the reading-time library with --target web, and load it from a minimal index.html with a textarea that updates the reading time as you type
- Serve the folder with any static server
- You could explain each point out loud to someone else
