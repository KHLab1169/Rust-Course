# Drain a queue with while let

Process a VecDeque of tasks with while let Some(task) = queue.pop_front(), where some tasks add follow-up tasks to the back. Stop when the queue is empty and print the order.

## Hints

- use std::collections::VecDeque;
- Represent a task as a (name, depth) tuple and add a child while depth < 2.
- Destructure in the pattern, while let Some((name, depth)) = ...

## Explanation

This is a breadth-first traversal. The loop ends naturally when pop_front returns None, with no index or counter to get wrong.

## Checklist

- Process a VecDeque of tasks with while let Some(task) = queue.pop_front(), where some tasks add follow-up tasks to the back
- Stop when the queue is empty and print the order
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
