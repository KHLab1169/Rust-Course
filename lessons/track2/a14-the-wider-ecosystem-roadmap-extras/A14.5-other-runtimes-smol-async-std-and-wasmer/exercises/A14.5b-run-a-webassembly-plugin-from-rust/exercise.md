# Run a WebAssembly plugin from Rust

Compile a tiny Rust function (fn score(n: i32) -> i32) to wasm32-unknown-unknown, then load and call it from a host program with Wasmer or Wasmtime. Add a test that the host rejects a module that doesn't export score, instead of panicking.

## Hints

- rustup target add wasm32-unknown-unknown; build the plugin as a cdylib with #[no_mangle] pub extern "C" fn score.
- Wasmtime: Engine, Module::from_file, Linker, instance.get_typed_func::<i32, i32>(&mut store, "score").
- get_typed_func returns an error for a missing export: map it to your own error type.

## Explanation

WebAssembly gives plugins a sandbox: the module can only touch what the host passes in, so a buggy or hostile plugin can't read your files. Wasmer and Wasmtime have similar APIs; checking for missing exports and turning them into errors is what keeps the host robust.

## Checklist

- The plugin builds to .wasm and the host calls score
- A missing export produces an error, not a panic
- You can explain why a WebAssembly plugin is safer than loading a native library
