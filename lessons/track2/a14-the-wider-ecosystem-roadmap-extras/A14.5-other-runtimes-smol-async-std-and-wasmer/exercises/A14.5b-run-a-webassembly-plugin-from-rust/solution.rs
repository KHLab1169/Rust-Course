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