# A sliding window

Write moving_average(values, window), which uses a VecDeque to keep the last window values and a running sum.

Specification:
- fn moving_average(values: &[f64], window: usize) -> Vec<f64> returns the average of each run of window neighbouring values, in order.
- Keep the last window values in a VecDeque and a running sum, adding each new value and subtracting the one that drops out.
- window is at least 1.

Examples:
- moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 3) is vec![2.0, 3.0, 4.0].

Edge cases: with fewer values than window, the result is empty. With window 1, the result is the values themselves.

## Hints

- Push each value to the back and add it to the sum.
- When the deque grows beyond window, pop_front and subtract.
- Once the deque is full, push sum / window as f64 to the output.

## Explanation

Keeping a running sum makes each step O(1) instead of re-adding the window. This is the same smoothing used on latency graphs in monitoring tools.
