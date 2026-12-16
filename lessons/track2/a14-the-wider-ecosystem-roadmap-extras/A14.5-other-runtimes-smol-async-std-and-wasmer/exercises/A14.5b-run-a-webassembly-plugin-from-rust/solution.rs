// plugin/src/lib.rs   (crate-type = ["cdylib"])
#[unsafe(no_mangle)]
pub extern "C" fn score(n: i32) -> i32 {
    n * 10
}

// host/src/main.rs   (wasmtime = "...")
use wasmtime::{Engine, Instance, Module, Store};

fn call_score(path: &str, n: i32) -> Result<i32, String> {
    let engine = Engine::default();
    let module = Module::from_file(&engine, path).map_err(|e| e.to_string())?;
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).map_err(|e| e.to_string())?;
    let score = instance
        .get_typed_func::<i32, i32>(&mut store, "score")
        .map_err(|_| String::from("plugin does not export score(i32) -> i32"))?;
    score.call(&mut store, n).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Wasmtime also reads the text format, so a test needs no compiled plugin.
    fn write_module(name: &str, text: &str) -> String {
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    #[test]
    fn calls_score() {
        let path = write_module("score_ok.wat", r#"(module (func (export "score") (param i32) (result i32) local.get 0 i32.const 10 i32.mul))"#);
        assert_eq!(call_score(&path, 4), Ok(40));
    }

    #[test]
    fn a_module_without_score_is_an_error() {
        let path = write_module("score_missing.wat", "(module)");
        assert!(call_score(&path, 4).unwrap_err().contains("does not export score"));
    }
}