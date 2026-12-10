$ cargo bench
set (no sync)           time:   [1.21 µs 1.23 µs 1.26 µs]
set (sync_data)         time:   [212.7 µs 218.3 µs 224.9 µs]
get (random, 100k keys) time:   [2.94 µs 2.98 µs 3.03 µs]
open (100k records)     time:   [18.41 ms 18.66 ms 18.93 ms]
# measured on a Ryzen 7 5800X with an NVMe SSD; numbers vary by disk

$ cargo publish --dry-run
   Packaging kvlog v0.1.0
   Verifying kvlog v0.1.0
   Compiling kvlog v0.1.0 (target/package/kvlog-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s)
   Uploading kvlog v0.1.0
warning: aborting upload due to dry run

$ cargo publish
   Published kvlog v0.1.0 at registry `crates-io`
# docs appear on docs.rs/kvlog a few minutes later