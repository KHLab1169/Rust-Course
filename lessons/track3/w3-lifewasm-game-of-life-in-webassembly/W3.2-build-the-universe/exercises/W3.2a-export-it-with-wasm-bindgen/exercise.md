# Export it with wasm-bindgen

Add #[wasm_bindgen] to Universe with a constructor that seeds a pseudo-random grid from a seed (no external RNG crate), plus tick, toggle, width, height and cells_ptr. Keep the native tests passing.

## Hints

- A tiny xorshift generator from a u32 seed is enough for a random start.
- cells_ptr returns self.cells.as_ptr().
- Methods called from JavaScript must take and return simple types.

## Explanation

A seeded generator makes demos shareable ("try seed 42") and tests deterministic, and avoids pulling in a random crate that needs extra configuration for WebAssembly. The tests still run natively with cargo test.

## Checklist

- Add #[wasm_bindgen] to Universe with a constructor that seeds a pseudo-random grid from a seed (no external RNG crate), plus tick, toggle, width, height and cells_ptr
- Keep the native tests passing
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
