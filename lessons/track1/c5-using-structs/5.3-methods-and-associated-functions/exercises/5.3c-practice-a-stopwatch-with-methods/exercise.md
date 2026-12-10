# Practice: A stopwatch with methods

Write a Stopwatch struct with an associated function and methods.

Specification:
- Stopwatch::new() returns a stopwatch with no laps (store them in a private Vec<u32> of milliseconds).
- lap(&mut self, ms) records a lap.
- total(&self) returns the sum of all laps as a u32.
- fastest(&self) returns the shortest lap as a u32, or 0 if there are no laps.
- laps(&self) returns the number of laps.

Examples:
- after lap(900) and lap(850), total() is 1750 and fastest() is 850

Edge cases: a new stopwatch has total 0 and fastest 0.

## Hints

- new is an associated function: it has no self and is called Stopwatch::new().
- Methods that change the stopwatch take &mut self; methods that only read take &self.
- for ms in &self.laps walks the laps without taking them out of the struct; keep a running total, or the best lap so far (start it at self.laps[0] after checking is_empty).

## Explanation

The receiver type documents intent: &mut self for lap, &self for the readers. Keeping laps private means callers can only add laps through lap, so the struct can't be put into a strange state.
