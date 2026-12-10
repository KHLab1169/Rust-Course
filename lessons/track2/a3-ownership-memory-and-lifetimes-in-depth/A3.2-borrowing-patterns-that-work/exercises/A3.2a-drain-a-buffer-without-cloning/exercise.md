# Drain a buffer without cloning

Write a Logger struct with a Vec<String> of pending lines and a method drain_to(&mut self, sink: &mut Vec<String>) that moves every line into the sink without cloning.

## Hints

- sink.append(&mut self.pending) moves all elements in one call.
- Or use sink.extend(mem::take(&mut self.pending)).
- Afterwards pending should be empty.

## Explanation

append moves the Strings' three-word headers, not their text, and reuses the sink's buffer. Both String vectors stay valid the whole time, so there is nothing for the borrow checker to complain about.

## Checklist

- Write a Logger struct with a Vec<String> of pending lines and a method drain_to(&mut self, sink: &mut Vec<String>) that moves every line into the sink without cloning
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
