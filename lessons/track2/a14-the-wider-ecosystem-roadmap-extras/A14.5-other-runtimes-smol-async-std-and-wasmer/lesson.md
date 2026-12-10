# Other runtimes: smol, async-std and Wasmer

Know what an async runtime actually does and the alternatives to Tokio: smol (small and composable), async-std (discontinued in 2025, its authors point to smol) and the futures crate's executor; and run WebAssembly modules from Rust with Wasmer or Wasmtime.

## Idea

`async fn` only describes work; a **runtime** runs it. At its core a runtime **polls** a future, and when the future returns `Pending`, it waits until the future's **waker** is called (because a socket became readable or a timer fired) before polling again. Around that core, a production runtime adds a scheduler for thousands of tasks, timers, and an I/O reactor built on the operating system's event APIs.

**Tokio** is the default choice and has the largest ecosystem. **smol** is a small runtime assembled from separate crates (async-executor, async-io, async-net), handy for libraries, tools and embedded Linux. **async-std** offered a std-like async API but was discontinued in 2025, and its authors recommend smol. Library authors often write runtime-agnostic code with the **futures** crate's traits and let the application choose.

A **WebAssembly runtime** is a different kind of runtime: **Wasmer** and **Wasmtime** load compiled `.wasm` modules and run them in a sandbox inside your program, which makes them a safe plugin system.

## How

- One runtime per application; don't mix Tokio-specific and smol-specific I/O types.
- smol: `smol::block_on(async { ... })`, `smol::spawn`.
- Runtime-agnostic libraries: depend on `futures` traits, not a runtime.
- Wasm plugins: compile to `wasm32-unknown-unknown`, load with Wasmtime or Wasmer, call typed exports.

## Common mistakes

**Mixing runtimes**, such as Tokio sockets inside smol: they need their own reactor.

**Blocking in async code** (std::thread::sleep, heavy loops): it stalls every task on that thread.

**Starting new projects on async-std.** It's discontinued; choose Tokio or smol.

## Key points

- A runtime polls futures and sleeps until wakers fire.
- Tokio is the default; smol is the small alternative; async-std is discontinued.
- Libraries can stay runtime-agnostic with the futures traits.
- Wasmer and Wasmtime run WebAssembly plugins in a sandbox.
