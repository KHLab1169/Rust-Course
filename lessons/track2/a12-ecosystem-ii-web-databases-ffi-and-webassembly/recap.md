# Recap: Ecosystem II: web, databases, FFI and WebAssembly

## Summary

- axum handlers are async functions whose parameters are extractors; anything implementing IntoResponse can be returned; oneshot tests routers without a network.
- rusqlite gives simple, safe SQLite access with parameters and RAII transactions; sqlx offers async, compile-time checked SQL for servers.
- FFI uses extern blocks, CString and CStr, and extern "C" with no_mangle; wrap every unsafe call in a small safe API with SAFETY comments.
- wasm-bindgen and wasm-pack compile Rust for the browser; the same code stays testable natively.
- Tauri, Bevy, embedded-hal and Leptos extend the same skills to desktop, games, firmware and full-stack web.

## Functions

| Call | What it does |
| --- | --- |
| Router::new().route(path, get(h).post(h)) | Define axum routes. |
| State<T> / Path<T> / Json<T> | Common axum extractors. |
| app.oneshot(request) | Test a router without a server. |
| conn.execute(sql, params![..]) | Run SQL with safe parameters. |
| conn.transaction()? / tx.commit()? | A transaction that rolls back on drop. |
| unsafe extern "C" { fn f(..); } | Declare foreign functions. |
| CString::new(s) / CStr::from_ptr(p) | Cross the C string boundary. |
| #[wasm_bindgen] | Export a function or type to JavaScript. |

## Next

Track 2 is complete. Track 3 turns these skills into portfolio projects you can show employers.

## Explore further

- Rebuild the Chapter 21 web server with axum and compare the amount of code.
- Try a Tauri app that wraps one of your CLI tools with a simple window.
