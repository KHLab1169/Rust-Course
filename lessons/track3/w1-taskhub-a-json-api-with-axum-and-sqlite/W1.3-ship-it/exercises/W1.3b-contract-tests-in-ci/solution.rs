// tests/api.rs
use serde_json::{json, Value};

#[tokio::test]
async fn full_flow() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, taskhub::app(taskhub::AppState::in_memory())).await.unwrap() });
    let base = format!("http://{addr}");
    let c = reqwest::Client::new();

    let created: Value = c.post(format!("{base}/tasks")).json(&json!({"title": "ship it"})).send().await.unwrap().json().await.unwrap();
    let id = created["id"].as_i64().unwrap();
    let list: Value = c.get(format!("{base}/tasks")).send().await.unwrap().json().await.unwrap();
    assert_eq!(list["total"], 1);
    let patched: Value = c.patch(format!("{base}/tasks/{id}")).json(&json!({"done": true})).send().await.unwrap().json().await.unwrap();
    assert_eq!(patched["done"], true);
    assert_eq!(c.delete(format!("{base}/tasks/{id}")).send().await.unwrap().status(), 204);
    assert_eq!(c.get(format!("{base}/tasks/{id}")).send().await.unwrap().status(), 404);
}

// .github/workflows/ci.yml: cargo test also runs the files in tests/, so this covers it
//   jobs:
//     check:
//       runs-on: ubuntu-latest
//       steps:
//         - uses: actions/checkout@v4
//         - uses: dtolnay/rust-toolchain@stable
//           with: { components: 'rustfmt, clippy' }
//         - uses: Swatinem/rust-cache@v2
//         - run: cargo fmt --check
//         - run: cargo clippy --all-targets -- -D warnings
//         - run: cargo test
//
// CV bullets (replace [..] with what you measured)
// - Built taskhub, a JSON API in Rust (axum, SQLite) with validation, pagination and graceful shutdown.
// - Tested it at three levels, with [N] tests running in [T] s in CI, including a full create, list,
//   update and delete flow over real HTTP.
