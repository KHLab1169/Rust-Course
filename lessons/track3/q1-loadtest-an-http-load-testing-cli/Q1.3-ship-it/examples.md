# Examples for Q1.3

## Worked example: A CI workflow for any Rust project

Running on three operating systems catches path and line-ending bugs early. rust-cache keeps CI fast by reusing compiled dependencies. The same workflow works for every project in this track.

## Example 1: One summary, two report formats, and a threshold

The same `Report` struct prints as an aligned summary for people and as one line of JSON for machines (via derived `Serialize`). The threshold turns the tool into a CI gate: a p99 of 412 ms fails a 300 ms budget with exit code 1, which `main` would return as `ExitCode::from(1)`.

## Example 2: A release workflow that builds binaries on every tag

Pushing a tag such as `v0.1.0` triggers three parallel builds, one per platform, and each uploads its binary to the same GitHub Release. `--locked` makes the build use exactly the versions in Cargo.lock. Tools like `cargo-dist` can generate a more complete version of this workflow, including installers.
