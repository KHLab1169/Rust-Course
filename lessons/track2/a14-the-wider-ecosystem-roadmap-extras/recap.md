# Recap: The wider ecosystem: roadmap extras

## Summary

- Use vetted crypto crates (RustCrypto, ring) and compare secrets in constant time; sodiumoxide is archived.
- actix-web, Rocket and Loco solve the same problems as axum in different styles; port one route to compare.
- clap's derive API replaced structopt; colour only when writing to a terminal; crossterm is the cross-platform terminal crate.
- UDP for independent datagrams, QUIC (quinn) for reliable encrypted streams over UDP, hyper underneath HTTP frameworks.
- A runtime polls futures and sleeps until woken; smol is the lightweight alternative now that async-std is discontinued; Wasmer and Wasmtime run WebAssembly plugins in a sandbox.
- Bevy keeps data in components and logic in systems; keep game rules testable without a window.
- Embedded drivers target embedded-hal traits, so they run on any chip and test against mocks; rppal drives a Raspberry Pi's GPIO.
- Tauri, gtk-rs/relm4, gpui, egui and iced cover desktop apps; keep the GUI a thin layer over a tested library.

## Functions

| Call | What it does |
| --- | --- |
| Sha256::digest(data) | A SHA-256 hash (RustCrypto sha2). |
| Hmac::<Sha256>::new_from_slice(key) | A keyed signature; verify with verify_slice. |
| #[derive(Parser)] | A command-line parser from a struct (clap). |
| std::io::stdout().is_terminal() | Whether output goes to a terminal. |
| UdpSocket::bind("127.0.0.1:0") | A UDP socket on a free port. |
| Query<(&mut Transform, &Velocity)> | A Bevy system's view of components. |
| Gpio::new()?.get(23)?.into_output() | An output pin on a Raspberry Pi (rppal). |
| #[tauri::command] | A Rust function the Tauri front end can call. |

## Next

Pick the area closest to the jobs you want and build one Track 3-sized project in it.
