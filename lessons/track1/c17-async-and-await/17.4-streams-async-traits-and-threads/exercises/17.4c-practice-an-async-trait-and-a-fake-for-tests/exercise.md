# Practice: An async trait and a fake for tests

Write a trait with an async method, a fake implementation, and a function that uses any implementation.

Specification:
- trait Fetcher { async fn fetch(&self, id: u32) -> Result<String, String>; } is given (async fn in traits is stable Rust).
- FakeFetcher holds pages: HashMap<u32, String>. fetch returns the page, or Err("not found: ID").
- async fn fetch_all<F: Fetcher>(f: &F, ids: &[u32]) -> (Vec<String>, Vec<String>) returns the pages that loaded and the error messages, each in order.

Examples:
- with pages 1 and 2, fetch_all(&fake, &[1, 3, 2]) gives ([page 1, page 2], ["not found: 3"])

Edge cases: no ids gives two empty Vecs.

The tests run your futures with a tiny block_on executor (no Tokio needed), so you can test async code with nothing but the standard library.

## Hints

- fetch can be written with ok_or_else on the HashMap lookup.
- fetch_all takes any F: Fetcher, so tests use the fake and the real program uses an HTTP client.
- match on each awaited Result and push to the right Vec.

## Explanation

Hiding the network behind a trait is what makes async code testable: the fake answers instantly and predictably. The allow attribute silences a lint about Send bounds that only matters for libraries used with multi-threaded runtimes.
