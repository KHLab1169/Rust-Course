# Drain a buffer without cloning

Write drain_to, which moves every pending line of a Logger into a sink without cloning.

Specification:
- struct Logger { pending: Vec<String> } and its log method are written for you.
- fn drain_to(&mut self, sink: &mut Vec<String>) moves every pending line to the end of sink, in order, and leaves pending empty.
- Don't clone the lines: move them.

Examples:
- With pending ["x"] and sink ["old"], drain_to leaves sink as ["old", "x"] and pending empty.

Edge cases: draining an empty Logger leaves the sink as it was. Draining twice moves each line once.

## Hints

- sink.append(&mut self.pending) moves all elements in one call.
- Or use sink.extend(std::mem::take(&mut self.pending)).
- Afterwards pending should be empty.

## Explanation

append moves the Strings' three-word headers, not their text, and reuses the sink's buffer. Both String vectors stay valid the whole time, so there is nothing for the borrow checker to complain about.
