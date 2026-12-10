# Shrink the binary

Measure the .wasm size of a release build, then add opt-level = "z", lto = true and codegen-units = 1 to the release profile and run wasm-opt if available. Record before and after sizes.

## Hints

- ls -l www/pkg/*.wasm shows the size.
- wasm-pack runs wasm-opt automatically when it is installed.
- Avoid formatting machinery (format!, panics with messages) in hot code if size matters.

## Explanation

Smaller WebAssembly loads faster, especially on phones. Optimising for size is often nearly free here because the simulation loop is tiny.

## Checklist

- Measure the .wasm size of a release build
- Add opt-level = "z", lto = true and codegen-units = 1 to the release profile and run wasm-opt if available
- Record before and after sizes
- You could explain each point out loud to someone else
