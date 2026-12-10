# Fix the elision trap

This method fails to let the result outlive the borrow of self: fn get(&self, key: &str) -> &str on a struct Config<'a> { raw: &'a str } that returns a slice of raw. Fix the signature and show the caller using the result after the Config is dropped.

## Hints

- Elision ties the output to &self.
- Write fn get(&self, key: &str) -> Option<&'a str> to tie it to raw instead.
- In a test, create the Config in an inner block and use the result outside.

## Explanation

With elision, the output would get the lifetime of &self, so it could not outlive cfg. Naming 'a states the truth: the value points into the original text. find_map with ? inside a closure is a tidy way to search and parse at once.

## Checklist

- This method fails to let the result outlive the borrow of self: fn get(&self, key: &str) -> &str on a struct Config<'a> { raw: &'a str } that returns a slice of raw
- Fix the signature and show the caller using the result after the Config is dropped
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
