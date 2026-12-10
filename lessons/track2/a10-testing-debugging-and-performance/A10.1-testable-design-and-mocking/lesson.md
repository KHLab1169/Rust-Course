# Testable design and mocking

Depend on traits instead of concrete services, inject fakes and mocks in tests, test time and randomness deterministically, and organise unit, integration and doc tests.

## Idea

Code is easy to test when its **dependencies are injected** rather than hard-wired. If a function sends email through a concrete SMTP client and reads `SystemTime::now()` directly, a test must send real email at the real time. If it depends on **traits** (`Mailer`, `Clock`) and receives implementations, production passes the real ones and tests pass **fakes**: a mailer that records messages, a clock that returns a fixed time. The same applies to randomness (inject a seeded RNG), the filesystem and HTTP.

Two styles of injection: **generics** (`struct Service<M: Mailer, C: Clock>`), which are zero-cost and resolved at compile time, and **trait objects** (`Box<dyn Mailer>`), which are flexible at run time. Both are fine; generics are the default when there's one implementation per program.

Fakes are hand-written test implementations with simple behaviour; **mocks** additionally verify how they were called. The `mockall` crate generates mocks with `#[automock]`, but simple hand-written fakes (often using `RefCell` or `Mutex` to record calls) are usually clearer. Organise tests in layers: unit tests in `#[cfg(test)] mod tests` next to the code, integration tests in `tests/` against the public API, and doc tests for examples.

## How

- Define small traits for side effects: `trait Clock { fn now(&self) -> u64; }`.
- Inject through generics or `Box<dyn Trait>`; production passes real implementations.
- Fakes record calls (`RefCell<Vec<_>>`) and return canned data.
- Control time and randomness: fixed clocks, seeded RNGs.
- Unit tests beside code; integration tests in `tests/`; doc tests for examples.

## Common mistakes

**Calling `now()`, `random()` or the network deep inside logic.** Inject them.

**Huge traits mirroring a whole client.** Define the few methods your code needs.

**Mocks that assert every call.** Tests break on refactors; check outcomes where possible.

## Key points

- Depend on small traits; inject real or fake implementations.
- Generics or trait objects both enable injection.
- Fakes record calls and return canned results.
- Control time and randomness for deterministic tests.
