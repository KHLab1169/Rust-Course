# Exercises that stay checklist-only

Most exercises have hidden tests. The ones below don't, on purpose: each needs something the grader
doesn't have, or has no single right answer. The learner ticks off a checklist instead.

The grader compiles one file with `rustc` and the standard library. It has no other crates, no Cargo
project and no network.

## Track 1

Of 240 exercises, 184 are fully tested, 2 are partly tested (`"partial": true`: the logic is checked,
and a checklist covers the rest) and 54 are checklist-only.

### Getting started

| Exercise | Why it has no tests |
| --- | --- |
| 1.1a, Install and report | setup and commands on the learner's computer |
| 1.1b, Local documentation | setup and commands on the learner's computer |
| 1.2a, Introduce yourself | prints the learner's own details |
| 1.2b, Read a compiler error | the compiler's error is the lesson, so the code must not compile at first |
| 1.3a, Your first Cargo project | setup and commands on the learner's computer |
| 1.3b, Debug versus release | setup and commands on the learner's computer |

### Programming a guessing game

| Exercise | Why it has no tests |
| --- | --- |
| 2.1a, Echo with a name | a whole program that reads typed input; functions come in chapter 3 |
| 2.1b, Two answers | a whole program that reads typed input; functions come in chapter 3 |
| 2.2a, Roll the dice | needs the rand crate |
| 2.2b, Read the lock file | reads a file of the learner's own project |
| 2.3a, Count the guesses | needs the rand crate |
| 2.3b, Limited lives | needs the rand crate |

### Common programming concepts

| Exercise | Why it has no tests |
| --- | --- |
| 3.1a, Fix the compile errors | the compiler's error is the lesson, so the code must not compile at first |
| 3.4b, The semicolon bug | the compiler's error is the lesson, so the code must not compile at first |

### Understanding ownership

| Exercise | Why it has no tests |
| --- | --- |
| 4.1a, Predict, then compile | the compiler's error is the lesson, so the code must not compile at first |
| 4.1b, Scopes and drops | the compiler's error is the lesson, so the code must not compile at first |

### Using structs

| Exercise | Why it has no tests |
| --- | --- |
| 5.1a, A Book struct | defining the struct is the whole exercise, so a starter that compiles with tests would be the answer |
| 5.2b, Debug with dbg! | `dbg!` output to look at; areas are tested in 5.2a |

### Packages, crates and modules

| Exercise | Why it has no tests |
| --- | --- |
| 7.1a, Library and binary | a Cargo project with several files |
| 7.1b, A second binary | a Cargo project with several files |
| 7.3b, Re-export a friendly API | the one `pub use` line is the exercise, so a starter that compiles with tests would be the answer |
| 7.4a, Split your geometry module | a Cargo project with several files |
| 7.4b, A nested module in a folder | a Cargo project with several files |

### Error handling

| Exercise | Why it has no tests |
| --- | --- |
| 9.1a, Read a backtrace | a backtrace to read |
| 9.3b, Decide and justify | a written answer |

### Writing automated tests

| Exercise | Why it has no tests |
| --- | --- |
| 11.2a, Mark a slow test | `cargo test` commands to run |
| 11.2b, Filter by name | `cargo test` commands to run |
| 11.3a, Add integration tests | a Cargo project with several files |
| 11.3b, Shared fixtures | a Cargo project with several files |

### An I/O project: minigrep

| Exercise | Why it has no tests |
| --- | --- |
| 12.1a, Create minigrep | a Cargo project with several files |
| 12.2a, Do the refactor | a Cargo project with several files |

### Iterators and closures

| Exercise | Why it has no tests |
| --- | --- |
| 13.3a, Update your minigrep | Clippy on the learner's own minigrep |

### More about Cargo and crates.io

| Exercise | Why it has no tests |
| --- | --- |
| 14.1a, Document your library | a Cargo project with several files |
| 14.1b, Tune a release profile | a size comparison on the learner's computer |
| 14.2b, Dry-run a publish | setup and commands on the learner's computer |
| 14.3a, Build a workspace | a Cargo project with several files |
| 14.3b, Install a tool | setup and commands on the learner's computer |

### Smart pointers

| Exercise | Why it has no tests |
| --- | --- |
| 15.1b, Box a large value | printed sizes to compare |
| 15.2a, A timer guard | printed times to look at |

### Fearless concurrency

| Exercise | Why it has no tests |
| --- | --- |
| 16.2b, A bounded queue | the order of the printed lines is the result |
| 16.3b, Spot the deadlock | the first version has to hang |
| 16.4b, Which are Send and Sync | the compiler's error is the lesson, so the code must not compile at first |

### Async and await

| Exercise | Why it has no tests |
| --- | --- |
| 17.1a, First async program | needs Tokio, a crate the grader doesn't have |
| 17.1b, Laziness in action | needs Tokio, a crate the grader doesn't have |
| 17.2a, Fetch three pages at once | needs Tokio, a crate the grader doesn't have |
| 17.2b, Spawned workers report back | needs Tokio, a crate the grader doesn't have |
| 17.3a, A health checker | needs Tokio, a crate the grader doesn't have |
| 17.3b, First response wins | needs Tokio, a crate the grader doesn't have |
| 17.4a, Batch a stream | needs Tokio, a crate the grader doesn't have |
| 17.4b, Async or threads | a written answer |

### Final project: a multithreaded web server

| Exercise | Why it has no tests |
| --- | --- |
| 21.1a, Build and visit it | a web server to open in a browser |
| 21.2a, Prove the slowdown, then fix it | a web server to open in a browser |
| 21.2b, Measure with a mini load test | timings on the learner's computer |
| 21.3a, Shut down after N requests | a running web server; its thread pool is the lesson |

## Track 2

Of 116 exercises, 55 are fully tested, 22 are partly tested and 39 are checklist-only.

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

## Track 3

Of 36 exercises, 8 are fully tested, 8 are partly tested and 20 are checklist-only. The six projects use
crates the grader doesn't have, so a step is partly tested when its logic can be written with the
standard library alone.

### loadtest: an HTTP load-testing CLI

| Exercise | Why it has no tests |
| --- | --- |
| Q1.1a, Write the README first | a README, written before the code |
| Q1.1b, List the test cases | a written list of test cases |
| Q1.3b, Release it | a release, a release workflow and CV bullets |

### testlens: a flaky test detector

| Exercise | Why it has no tests |
| --- | --- |
| Q2.1a, Define the report | a written design of the report |
| Q2.1b, Collect sample data | JUnit XML fixture files, not Rust code |
| Q2.3b, Document and publish | a README, CI, a release and CV bullets |

### logwatch: a log-based intrusion detector

| Exercise | Why it has no tests |
| --- | --- |
| Q3.1a, Threat model in one page | a written threat model |
| Q3.1b, Fixture logs | a fixture log file, not Rust code |
| Q3.3a, Benchmark on a big log | a timing on the learner's machine |
| Q3.3b, Run it as a service | a systemd unit file and setup steps |

### taskhub: a JSON API with axum and SQLite

| Exercise | Why it has no tests |
| --- | --- |
| W1.1a, Decide the edge cases | a written list of edge cases |
| W1.1b, Sketch the project layout | a written project layout |
| W1.3b, Contract tests in CI | tests against the real server over HTTP, and CI |

### kvlog: a persistent key-value store

| Exercise | Why it has no tests |
| --- | --- |
| W2.1b, Write the design notes | written design notes |
| W2.3a, Benchmark the engine | criterion benchmarks, timed on the learner's machine |
| W2.3b, Document guarantees and publish | a README and publishing to crates.io |

### lifewasm: Game of Life in WebAssembly

| Exercise | Why it has no tests |
| --- | --- |
| W3.1b, Plan the browser side | a written plan |
| W3.2b, Draw it in the browser | HTML and JavaScript, in a browser |
| W3.3a, Shrink the binary | the size of a WebAssembly build on the learner's machine |
| W3.3b, Write the README and CV bullets | a README and CV bullets |
