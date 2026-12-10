# Examples for A10.3

## Worked example: Instrumented code with tracing

tracing records structured fields, not just text, and #[instrument] adds a span so every log line inside a function carries its arguments. For interactive debugging, rust-gdb and rust-lldb (or VS Code with CodeLLDB) understand Rust types. For performance, cargo bench with criterion gives statistically sound timings, and cargo flamegraph shows where time goes.

## Example 1: Instrumented code with tracing

Every event carries the span `checkout{order_id=...}`, so you can tell which order each line belongs to without repeating the id. Fields like `item` and `remaining` are structured data that a JSON subscriber would emit as keys. `dbg!` printed the expression and value with its source location (to stderr) and passed the value through.

## Example 2: Benchmarking with criterion and finding hot spots

criterion reports a confidence interval rather than a single number, and compares against the previous run, so "-37.9%, p = 0.00" means a real improvement rather than noise. `black_box` stops the compiler from optimising the benchmarked work away. The benchmark is registered in Cargo.toml with `[[bench]] name = "encode" harness = false`, and criterion goes in `[dev-dependencies]`.
