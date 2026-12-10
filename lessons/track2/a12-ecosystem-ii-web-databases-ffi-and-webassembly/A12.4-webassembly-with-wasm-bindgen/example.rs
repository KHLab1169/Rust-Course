// Cargo.toml:
// [lib]
// crate-type = ["cdylib", "rlib"]
// [dependencies]
// wasm-bindgen = "0.2"
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn reading_time(text: &str) -> String {
    let words = text.split_whitespace().filter(|w| !w.starts_with('#')).count();
    let minutes = (words as f64 / 200.0).ceil() as u32;
    format!("{words} words, about {minutes} min read")
}

#[wasm_bindgen]
pub struct Counter { count: u32 }

#[wasm_bindgen]
impl Counter {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Counter { Counter { count: 0 } }
    pub fn increment(&mut self) -> u32 { self.count += 1; self.count }
}

// $ wasm-pack build --target web
// In JavaScript:
// import init, { reading_time, Counter } from "./pkg/reading.js";
// await init();
// reading_time(document.querySelector("textarea").value);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_words() {
        assert_eq!(reading_time("# Title\nhello world"), "3 words, about 1 min read"); // the # marker is not a word
        let mut c = Counter::new();
        c.increment();
        assert_eq!(c.increment(), 2);
    }
}