# Plan the tool

Define what the tool measures (throughput, latency percentiles, status codes, errors), the command-line interface, and a design that keeps the statistics code independent from the network so it can be tested.

## Idea

A load tester answers one question: **how does a service behave under a given amount of concurrent traffic?** Before writing code, decide what to measure. **Throughput** is completed requests per second. **Latency** is how long each request took, and it must be reported as **percentiles** (p50, p95, p99), not an average: the average hides the slow tail, and the tail is what users feel and what service-level objectives are written against. Also count **status codes** (a fast stream of 500s is not success) and **errors** (timeouts, refused connections), kept separate from HTTP responses.

Then design the interface the way users will type it: `loadtest http://localhost:3000/health -n 1000 -c 50 --timeout 5s --json`. The number of requests, the concurrency, a timeout and an output format cover most needs; extras (custom headers, a request body, a duration-based mode) can wait for later versions.

The key design decision is **separating the statistics and the scheduling from the network**. A `Target` trait with one method, "perform one request and report the outcome", lets the real app use reqwest while tests use a fake target that returns scripted outcomes instantly. The percentile code, the concurrency limiter and the report can then be tested exhaustively without a server, which is exactly how professional tools stay trustworthy.

## How

- Measure throughput, latency percentiles (p50/p95/p99), status counts and errors.
- Model outcomes as an enum: a response with status and latency, or an error with a kind.
- Validate the plan up front: positive counts, concurrency ≤ requests, sane timeout.
- Hide the network behind a `Target` trait; fakes in tests, reqwest in the app.
- Sketch the CLI and the report before writing the core.

## Common mistakes

**Reporting average latency.** Report percentiles; the tail matters most.

**Counting 500 responses as successes.** Track status codes separately from errors.

**Testing the core against a real server.** Put the network behind a trait and use fakes.

## Key points

- Measure throughput, latency percentiles, statuses and errors.
- Validate plans before sending anything.
- A Target trait separates the core from the network.
- Design the CLI and report first.
