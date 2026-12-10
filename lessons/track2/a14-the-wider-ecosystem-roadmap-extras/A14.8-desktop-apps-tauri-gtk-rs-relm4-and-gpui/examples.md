# Examples for A14.8

## Worked example: A Tauri command called from the web front end

Tauri apps are small because they use the operating system's web view instead of bundling a browser, and the front end can only call the commands you register. gtk-rs gives native Linux-first widgets, with relm4 adding an Elm-style update/view structure; gpui powers Zed and suits fast, GPU-drawn tools; egui (immediate mode) and iced (Elm-style) are pure Rust and easy to start with.

## Example 1: An Elm-style update you can test without a window

The view would just display `m.results` and `m.error`; every behaviour worth testing lives in `update`. Tauri apps get the same benefit by keeping commands thin and putting logic in a library the commands call.
