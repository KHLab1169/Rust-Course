# Exercises that stay checklist-only

Most exercises have hidden tests. The ones below don't, on purpose: each needs something the grader
doesn't have, or has no single right answer. The learner ticks off a checklist instead.

The grader compiles one file with `rustc` and the standard library. It has no other crates, no Cargo
project and no network.

## Track 2

Of 116 exercises, 55 are fully tested, 22 are partly tested (`"partial": true`: the logic is checked,
and a checklist covers the rest) and 39 are checklist-only.

### Foundations, fast review

| Exercise | Why it has no tests |
| --- | --- |
| A1.1a, Set up your editor | editor setup |
| A1.1b, Clippy clean-up | Clippy on the learner's own minigrep |

### Ownership, memory and lifetimes in depth

| Exercise | Why it has no tests |
| --- | --- |
| A3.1b, Cheap moves, expensive clones | timings on the learner's machine |

### Error handling design

| Exercise | Why it has no tests |
| --- | --- |
| A4.2a, Convert your error to thiserror | the task is the `thiserror` derive itself; the hand-written version is tested in A4.1a |

### Crates, Cargo and documentation

| Exercise | Why it has no tests |
| --- | --- |
| A6.1b, Organise by feature | a written sketch |
| A6.2a, Add an optional feature | the task is a Cargo feature with an optional crate |
| A6.2b, Audit and inspect | works on the learner's own project, with the advisory database |
| A6.3a, Document a module properly | the result is rustdoc pages and doc tests, which need Cargo |
| A6.3b, Test the README | doc tests from a README, which need Cargo |

### Concurrency and parallelism

| Exercise | Why it has no tests |
| --- | --- |
| A7.3b, When parallel is slower | timings on the learner's machine, with `rayon` |

### Async Rust with Tokio

| Exercise | Why it has no tests |
| --- | --- |
| A8.1b, Keep the runtime responsive | shows how Tokio's own runtime behaves |
| A8.2b, Time out slow clients | Tokio's timer on a real socket |
| A8.3b, Broadcast events to subscribers | Tokio's broadcast channel, and a written explanation |

### Macros and metaprogramming

| Exercise | Why it has no tests |
| --- | --- |
| A9.2a, Build the derive | a procedural macro needs its own crate, with `syn` and `quote` |
| A9.2b, A builder derive (stretch) | a procedural macro needs its own crate, with `syn` and `quote` |
| A9.3b, Macro or builder | a written answer |

### Ecosystem I: data, CLIs and HTTP

| Exercise | Why it has no tests |
| --- | --- |
| A11.1a, Load a config file | the task is the serde attributes and the TOML file |
| A11.3a, A JSON API client | a live HTTP request |
| A11.3b, Parallel requests with a limit | live HTTP requests |

### Ecosystem II: web, databases, FFI and WebAssembly

| Exercise | Why it has no tests |
| --- | --- |
| A12.2a, A repository over SQLite | the task is the SQL, which needs a database |
| A12.2b, Transactions keep data consistent | the task is the SQL transaction; the rules of a transfer are tested in A4.1a |
| A12.4a, Build and run it in a page | WebAssembly in a page |
| A12.4b, Pick the right ecosystem crate | a written answer |

### Career toolkit: Rust in QA, CI and Python

| Exercise | Why it has no tests |
| --- | --- |
| A13.1b, Write the workflow for one of your repositories | a CI workflow |
| A13.2b, Ship your edit distance to Python | a Python module built with PyO3; its two functions are tested in A13.2a |
| A13.3b, Add two new kinds of test to a project | works on the learner's own crate |
| A13.4b, Write up a flaky test diagnosis | a written answer |
| A13.5b, Model answers for five classic questions | a written answer |

### The wider ecosystem: roadmap extras

| Exercise | Why it has no tests |
| --- | --- |
| A14.2b, Port one taskhub route to actix-web | an actix-web route in the learner's own project |
| A14.4b, A QUIC echo with quinn | QUIC over a network, and timings |
| A14.5b, Run a WebAssembly plugin from Rust | needs a WebAssembly runtime |
| A14.7b, Drive real or simulated hardware | needs hardware or a simulator |
| A14.8b, A desktop front end for one of your projects | a desktop window around the learner's own project |

### Software engineering practice

| Exercise | Why it has no tests |
| --- | --- |
| A15.1b, Cost table for a feature you know | a written answer |
| A15.2b, When would you really use a linked list? | a written answer |
| A15.3b, A migration and a query you can explain | migrations and query plans in a real database |
| A15.4b, Add tracing to a small service | `tracing` output from the learner's own program |
| A15.5b, Ship one of your projects | Docker, CI and a pull request |
| A15.6b, Design a URL shortener on one page | a written answer |
