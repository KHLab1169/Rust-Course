# Examples for A4.1

## Worked example: A config loader with its own error type

Callers can match on the variant to decide what to do, Display gives a human message, and source chains to the lower-level cause without repeating it. The From impls are what let ? convert automatically.

## Example 1: A config loader with its own error type

Each failure is a distinct variant callers can match on (here to tag the kind). `?` converted the I/O error through `From`, and `map_err` built the parse variant with its line number. `report` walked the `source()` chain, so messages read like "line 2: expected a number: invalid digit found in string" without any variant repeating its cause.

## Example 2: ? needs a From conversion

`?` tries to convert the `io::Error` into `AppError` with `From`, and no such implementation exists, so the compiler reports that `?` couldn't convert the error and suggests implementing `From<std::io::Error>`. Adding the `From` impl (or a `map_err`) is what makes `?` work across error types.
