# Practice: A bounded stack that keeps its promises

Write BoundedStack, whose fields are private so its rules can't be broken from outside.

Specification:
- BoundedStack::new(capacity) creates an empty stack.
- push(&mut self, value: i32) -> Result<(), i32> returns Err(value) (giving the value back) when full.
- pop(&mut self) -> Option<i32>; peek(&self) -> Option<&i32>; len(&self) -> usize; is_empty(&self) -> bool.
- average(&self) -> Option<f64> returns the mean of the values, kept up to date in a private running total so it never loops.

Examples:
- capacity 2: push 1, push 2, push 3 gives Err(3)

Edge cases: average of an empty stack is None; pop updates the average.

## Hints

- Private fields mean only these methods can change items and total, so they always agree.
- Update total in both push and pop.
- pop can use ? on the Option from Vec::pop.

## Explanation

Encapsulation in Rust is privacy at the module level rather than classes: outside code can only use the public methods, so the running total can never drift from the items. Returning Err(value) on a full stack gives ownership back instead of silently dropping the value.
