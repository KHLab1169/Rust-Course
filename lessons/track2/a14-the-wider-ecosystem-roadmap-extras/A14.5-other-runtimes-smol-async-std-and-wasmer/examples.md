# Examples for A14.5

## Worked example: What a runtime does, in 30 lines

Real runtimes add a scheduler for many tasks, timers, and an I/O reactor (epoll, kqueue or IOCP) that wakes tasks when sockets are ready. smol packages those pieces as small crates (async-executor, async-io), which is why it's popular for libraries and embedded Linux. A WebAssembly runtime like Wasmer or Wasmtime is a different kind of runtime: it runs compiled .wasm modules in a sandbox inside your program.

## Example 1: A future that needs two polls

This is the protocol every runtime speaks: Pending plus a wake-up, then another poll. A real reactor calls the waker when the operating system reports the socket is ready, so no CPU is wasted spinning; this loop just polls again immediately.
