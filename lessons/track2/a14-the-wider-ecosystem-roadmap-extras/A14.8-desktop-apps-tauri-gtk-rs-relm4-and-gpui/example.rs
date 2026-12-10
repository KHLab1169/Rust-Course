// src-tauri/src/lib.rs
#[tauri::command]
fn search(query: &str, text: &str) -> Vec<String> {
    text.lines().filter(|l| l.contains(query)).map(String::from).collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![search])
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

// In the front end (JavaScript or TypeScript):
//
// import { invoke } from "@tauri-apps/api/core";
// const lines = await invoke("search", { query: "to", text: poem });