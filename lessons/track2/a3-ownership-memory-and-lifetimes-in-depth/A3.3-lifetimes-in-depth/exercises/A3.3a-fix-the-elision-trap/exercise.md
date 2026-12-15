# Fix the elision trap

The starter's get returns a slice of raw, but its signature ties the result to the borrow of self, so the value can't outlive the Config. Fix the signature so a caller can use the result after the Config is dropped.

Specification:
- struct Config<'a> { raw: &'a str } holds lines of "key = value" text: it's written for you.
- fn get(&self, key: &str) -> Option<&'a str> returns the trimmed value of the first line whose trimmed key is exactly key, or None. Lines without = are skipped.
- The result points into raw, so it can outlive the Config that found it.

Examples:
- For "host = localhost\nport = 8080", get("port") is Some("8080"), and it's still usable after the Config is dropped.

Edge cases: get("missing") is None. Keys must match exactly: get("po") is None.

## Hints

- Elision ties the output to &self.
- Write fn get(&self, key: &str) -> Option<&'a str> to tie it to raw instead.
- In a test, create the Config in an inner block and use the result outside.

## Explanation

With elision, the output would get the lifetime of &self, so it could not outlive cfg. Naming 'a states the truth: the value points into the original text. find_map with ? inside a closure is a tidy way to search and parse at once.
