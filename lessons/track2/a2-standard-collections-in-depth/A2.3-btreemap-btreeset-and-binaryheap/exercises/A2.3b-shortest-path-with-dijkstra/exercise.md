# Shortest path with Dijkstra

Implement Dijkstra's algorithm over an adjacency list Vec<Vec<(usize, u32)>> using a min-heap, returning the distance from a start node to every node (None if unreachable).

## Hints

- Push Reverse((distance, node)) so the closest node pops first.
- Skip a popped entry if its distance is larger than the best known.
- Relax each edge, pushing improved distances.

## Explanation

is_some_and and is_none_or keep the Option logic readable. Dijkstra is the classic use of a priority queue and appears in routing, networking and game AI.

## Checklist

- Implement Dijkstra's algorithm over an adjacency list Vec<Vec<(usize, u32)>> using a min-heap, returning the distance from a start node to every node (None if unreachable)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
