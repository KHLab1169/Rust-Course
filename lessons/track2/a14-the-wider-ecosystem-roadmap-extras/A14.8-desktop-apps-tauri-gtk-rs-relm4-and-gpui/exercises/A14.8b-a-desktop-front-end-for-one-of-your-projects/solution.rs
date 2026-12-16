// src-tauri/src/lib.rs: the command layer around the kvlog library from W2
use kvlog::KvStore;
use std::sync::Mutex;

type Db = Mutex<KvStore>;

/// Everything the command does, as a plain function, so a test needs no window.
fn lookup(db: &Db, key: &str) -> Result<Option<String>, String> {
    let mut store = db.lock().map_err(|_| "the store is unavailable".to_string())?;
    let value = store.get(key.as_bytes()).map_err(|e| e.to_string())?;
    Ok(value.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
}

#[tauri::command]
fn get_key(db: tauri::State<'_, Db>, key: String) -> Result<Option<String>, String> {
    lookup(&db, &key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_saved_key_and_reports_a_missing_one() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = KvStore::open(&dir.path().join("app.log")).unwrap();
        store.set(b"lang", b"rust").unwrap();
        let db = Mutex::new(store);
        assert_eq!(lookup(&db, "lang"), Ok(Some("rust".to_string())));
        assert_eq!(lookup(&db, "nope"), Ok(None));
    }
}
