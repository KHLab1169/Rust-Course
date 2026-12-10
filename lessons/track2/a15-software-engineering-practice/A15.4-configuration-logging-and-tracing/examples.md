# Examples for A15.4

## Worked example: Levels and fields: what a structured log line carries

This is the shape the real crates give you: log (the facade: info!, warn!, error!) and tracing (the same, plus fields and spans). A level filters cheaply, a target says which part of the program spoke, and key=value fields make the line searchable: 'row=2 value="x7"' is what you need to fix the data. In a service, tracing with tracing-subscriber writes these as JSON and a span ties together every line of one request.

## Example 1: Settings parsed once, with every problem listed

The first call fills in defaults and normalises the level; the second reports all three problems in one go, so an operator fixes them in one deploy instead of three. In a real binary `main` would build the map from `std::env::vars()` and call `std::process::exit(1)` after printing.

## Example 2: A span ties together every line of one request

Every line carries the request it belongs to, and the inner lines also carry the user, without passing either value into `event` by hand. That is what tracing's spans and `#[instrument]` give you: when two requests interleave in a busy service, you can still pull out all the lines for r-102 and see exactly where it went wrong.
