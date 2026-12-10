# Examples for A6.3

## Worked example: Doc tests with ? and hidden lines

Lines starting with # inside a doc example run but are hidden in the rendered docs, which lets examples use ? without clutter. [`format_secs`] becomes a clickable link that rustdoc checks. missing_docs warns about every undocumented public item.

## Example 1: Doc tests with ?, hidden lines and intra-doc links, run by cargo test

The doc comment's example uses `?` and ends with a hidden `Ok::<(), String>(())` line; readers see three clean lines, while `cargo test` compiles and runs the full block as a doc test in a real crate named `temps`. The intra-doc links become clickable, checked links in the generated HTML. Here, the unit test exercises the same behaviour.

## Example 2: What rustdoc and doc tests report

Each code block in a doc comment becomes a named test with its file and line, so a broken example fails CI. With `#![warn(missing_docs)]`, adding a public method without a doc comment produces a warning pointing at it, keeping documentation coverage complete over time.
