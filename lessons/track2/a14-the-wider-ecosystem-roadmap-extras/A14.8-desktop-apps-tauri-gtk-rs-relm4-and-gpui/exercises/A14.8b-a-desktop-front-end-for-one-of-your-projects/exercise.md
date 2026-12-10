# A desktop front end for one of your projects

Give kvlog or testlens a small desktop window with Tauri or egui: a search box, a results list and an error message area. Keep the logic in your existing library crate, call it from the GUI layer, and write one end-to-end test of the command layer (the Tauri command or the egui app's update function) without opening a window.

## Hints

- Tauri: put your library in the workspace and call it from #[tauri::command] functions.
- egui: eframe::run_native with a struct implementing eframe::App; logic goes in plain methods you can test.
- Return Result from commands so the UI can show errors instead of crashing.

## Explanation

Keeping the GUI as a thin layer over a tested library is the same rule as the PyO3 wrapper and the hardware adapter: the parts that are hard to test stay small. A desktop front end also makes a portfolio project far easier to demo in an interview.

## Checklist

- The window searches and shows results from your library
- Errors appear in the UI instead of crashing
- The logic is tested without opening a window
