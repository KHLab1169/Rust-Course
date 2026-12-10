// Tauri command layer around an existing library
#[tauri::command]
fn get_key(state: tauri::State<'_, std::sync::Mutex<kvlog::Store>>, key: String) -> Result<Option<String>, String> {
    let store = state.lock().map_err(|_| "store is unavailable".to_string())?;
    store.get(&key).map_err(|e| e.to_string())
}

#[test]
fn missing_key_is_none() {
    let store = kvlog::Store::open_temp().unwrap();
    assert_eq!(store.get("nope").unwrap(), None);
}