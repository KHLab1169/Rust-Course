# A sliding window

Write moving_average(values: &[f64], window: usize) -> Vec<f64> using a VecDeque to keep the last window values and a running sum.

## Hints

- Push each value to the back and add it to the sum.
- When the deque grows beyond window, pop_front and subtract.
- Once the deque is full, push sum / window as f64 to the output.

## Explanation

Keeping a running sum makes each step O(1) instead of re-adding the window. This is the same smoothing used on latency graphs in monitoring tools.

## Checklist

- Write moving_average(values: &[f64], window: usize) -> Vec<f64> using a VecDeque to keep the last window values and a running sum
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
