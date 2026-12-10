# Desktop apps: Tauri, gtk-rs, relm4 and gpui

Choose a way to build desktop GUIs in Rust: Tauri (a web front end with a Rust back end), gtk-rs and its Elm-style layer relm4 for native GTK apps, gpui (the GPU-accelerated framework behind the Zed editor), and pure-Rust toolkits such as egui and iced.

## Idea

Rust has several ways to build desktop apps, and they differ mostly in where the interface comes from. **Tauri** pairs a web front end (HTML, CSS, any JavaScript framework) with a Rust back end; it uses the operating system's web view, so apps are small, and the front end can only call the Rust **commands** you register. **gtk-rs** binds GTK for native Linux-first apps, and **relm4** adds an Elm-style structure (model, messages, update, view) on top. **gpui** is the GPU-accelerated framework built for the Zed editor. Pure-Rust toolkits include **egui** (immediate mode: describe the UI every frame) and **iced** (Elm-style).

Whichever you choose, the architecture advice is the same as for PyO3 wrappers and hardware adapters: keep the GUI a **thin layer** over a library crate that holds the logic and its tests. Return `Result` from commands so the interface can show errors instead of crashing.

## How

- Tauri: `#[tauri::command]` functions, `generate_handler!`, `invoke("name", args)` in the front end.
- relm4: a model struct, a message enum, `update` and a view macro.
- egui: implement `eframe::App` and draw widgets in `update` each frame.
- Logic in a library crate; the GUI calls it; tests target the library and the command layer.

## Common mistakes

**Logic inside widget callbacks**, untestable without clicking through a window.

**Commands that panic** on bad input instead of returning `Result`.

**Exposing broad file or shell access** to a Tauri front end; register only the commands it needs.

## Key points

- Tauri: web front end, Rust commands, small binaries.
- gtk-rs and relm4 for native GTK; gpui for GPU-drawn apps; egui and iced in pure Rust.
- Thin GUI over a tested library; Elm-style updates are easy to test.
