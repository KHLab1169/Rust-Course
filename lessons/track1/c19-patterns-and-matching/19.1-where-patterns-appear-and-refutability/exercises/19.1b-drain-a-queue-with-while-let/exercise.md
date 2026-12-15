# Drain a queue with while let

Write process, which works through a VecDeque of tasks with while let Some(...) = queue.pop_front(). Some tasks add follow-up tasks to the back, and the loop stops when the queue is empty.

Specification:
- A task is a (name, depth) tuple: (String, u32). The queue starts with ("root", 0).
- fn process(max_depth: u32) -> Vec<String> takes tasks from the front until the queue is empty and returns their names in the order they were processed.
- A task whose depth is below max_depth adds two follow-ups to the back: "<name>.a" and "<name>.b", at depth + 1.

Examples:
- process(1) returns ["root", "root.a", "root.b"].
- process(2) returns ["root", "root.a", "root.b", "root.a.a", "root.a.b", "root.b.a", "root.b.b"].

Edge cases: process(0) returns just ["root"].

## Hints

- use std::collections::VecDeque; then VecDeque::from([("root".to_string(), 0)]).
- Destructure in the pattern: while let Some((name, depth)) = queue.pop_front().
- push_back adds to the end, so every task at one depth is done before the next depth starts.

## Explanation

This is a breadth-first traversal. The loop ends naturally when pop_front returns None, with no index or counter to get wrong.
