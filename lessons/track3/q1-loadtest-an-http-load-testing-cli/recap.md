# Recap: loadtest: an HTTP load-testing CLI

## Summary

- Separate the network adapter (Target) from scheduling and statistics so the core is testable without a network.
- buffer_unordered gives a closed-loop load model with a fixed concurrency.
- Nearest-rank percentiles are simple and explainable; hdrhistogram scales to huge sample counts.
- Classify errors (timeout, connect, other) so reports point at causes.
- CI on three operating systems plus release binaries make the project easy to trust and try.

## Functions

| Call | What it does |
| --- | --- |
| trait Target { fn hit(&self) -> impl Future<Output = Outcome> } | The seam between logic and network. |
| stream::iter(..).map(..).buffer_unordered(c) | Concurrency-limited requests. |
| reqwest::Client::builder().timeout(..) | A reusable client with a timeout. |
| e.is_timeout() / e.is_connect() | Classify request failures. |
| clap derive | The command-line interface. |
| GitHub Actions + rust-cache | Continuous integration. |

## Next

Q2 builds a test-report analyser that finds flaky tests.

## Explore further

- Add a --rate option for an open-loop model (fixed requests per second) and explain how its results differ.
- Record latencies into hdrhistogram and print a text histogram.

## Repository

loadtest

## For your CV

- Built loadtest, an async HTTP load-testing CLI in Rust (Tokio, reqwest, clap) that drives [N] concurrent requests and reports p50/p95/p99 latency, throughput and error classes.
- Designed the scheduler and statistics behind a trait seam, reaching [X]% test coverage with deterministic fake targets and CI on Linux, macOS and Windows.
