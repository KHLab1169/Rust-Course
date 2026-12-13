// Cargo.toml
// [lib]
// crate-type = ["cdylib", "rlib"]
// [dependencies]
// wasm-bindgen = "0.2"
// [profile.release]
// opt-level = "s"
// lto = true

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WordStats {
    pub words: usize,
    pub headings: usize,
    pub minutes: usize,
}

#[wasm_bindgen]
pub fn word_stats(markdown: &str) -> WordStats {        // the string is copied from JS into WASM memory
    let s = crate::analyse(markdown);
    WordStats { words: s.words, headings: s.headings, minutes: s.minutes }
}

// --- index.html ---------------------------------------------------------------
// <textarea id="md"></textarea> <p id="out"></p>
// <script type="module">
//   import init, { word_stats } from "./pkg/mdstats.js";
//   await init();                                        // fetch and instantiate the .wasm
//   const md = document.getElementById("md");
//   md.addEventListener("input", () => {
//     const s = word_stats(md.value);
//     document.getElementById("out").textContent = `${s.words} words, ${s.minutes} min read`;
//   });
// </script>
//
// $ wasm-pack build --target web --release
// [INFO]: Optimizing wasm binaries with `wasm-opt`...
// [INFO]: :-) Your wasm pkg is ready to publish at ./pkg.
// $ ls -lh pkg/*.wasm
// -rw-r--r-- 1 noor noor 19K mdstats_bg.wasm