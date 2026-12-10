use std::sync::{Arc, Mutex};

async fn save(_v: u32) {}

#[tokio::main]
async fn main() {
    let state = Arc::new(Mutex::new(0u32));
    let s = state.clone();
    tokio::spawn(async move {
        let mut guard = s.lock().unwrap();
        *guard += 1;
        save(*guard).await;               // the guard is still alive here
    })
    .await
    .unwrap();
}