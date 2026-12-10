# Traffic light

Make an enum Light { Red, Yellow, Green } with a method next(&self) -> Light and a method seconds(&self) -> u32. Print a full cycle starting from Red.

## Hints

- Derive Debug and Clone, Copy so you can print and reuse lights easily.
- next matches self and returns the following light.
- Loop three times, printing the light and its time, then moving to next().

## Explanation

Deriving Copy lets light = light.next() replace the value freely. A state machine like this, where every transition is spelled out in a match, is impossible to leave half-handled.

## Checklist

- Make an enum Light { Red, Yellow, Green } with a method next(&self) -> Light and a method seconds(&self) -> u32
- Print a full cycle starting from Red
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
