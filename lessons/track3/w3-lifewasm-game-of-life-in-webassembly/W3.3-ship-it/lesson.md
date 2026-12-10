# Ship it

Build with wasm-pack in release mode, measure and shrink the .wasm size, deploy to GitHub Pages with a workflow, and write a README with a live demo link and a GIF.

## Idea

Shipping lifewasm means a **live demo** anyone can open. Build with **`wasm-pack build --target web --release`**, which compiles to WebAssembly, runs wasm-bindgen and optimises with `wasm-opt`, producing `pkg/` with the `.wasm` module and its JavaScript glue. A static `index.html` imports it as an ES module, so no bundler is required.

**Measure and shrink** the module, because size is load time. Release-profile settings make a large difference: `opt-level = "s"` or `"z"` (optimise for size), `lto = true` (link-time optimisation removes unused code across crates), `codegen-units = 1`, and `panic = "abort"` (drops unwinding machinery). Avoid pulling in heavy dependencies and formatting machinery in hot paths. `twiggy` shows what takes space in a `.wasm` file. A Game of Life core can be under 20 KB.

**Deploy to GitHub Pages** with a workflow: on every push to `main`, install Rust and wasm-pack, build, and upload the site folder with `actions/upload-pages-artifact` and `actions/deploy-pages`. The README then leads with the **live demo link** and an animated GIF, followed by how it works (Rust computes, JS draws, shared memory), how to build locally, and what you'd add next (patterns library, speed control, bit-packed cells). It's a portfolio piece people can try in five seconds.

## How

- `wasm-pack build --target web --release`; serve `index.html` + `pkg/`.
- `[profile.release] opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`.
- Inspect size with `ls -lh` and `twiggy top`.
- GitHub Pages workflow: build, `upload-pages-artifact`, `deploy-pages`.
- README: demo link and GIF first, then design, build steps and next ideas.

## Common mistakes

**Deploying a debug build.** It's dozens of times larger. Always `--release` with size settings.

**A demo link buried at the bottom of the README.** Put the link and a GIF first.

**Deploying without running tests.** Run native tests in the same workflow first.

## Key points

- wasm-pack builds a ready-to-serve package; no bundler needed.
- Size settings and wasm-opt shrink the module dramatically.
- GitHub Actions deploys the demo to Pages on every push.
- Lead the README with a live link and a GIF.
