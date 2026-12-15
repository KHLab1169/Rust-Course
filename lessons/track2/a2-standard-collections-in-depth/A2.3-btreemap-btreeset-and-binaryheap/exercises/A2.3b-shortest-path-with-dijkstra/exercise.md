# Shortest path with Dijkstra

Implement Dijkstra's algorithm over an adjacency list with a min-heap, returning the distance from a start node to every node, or None for a node that can't be reached.

Specification:
- The graph is a slice of adjacency lists: graph[n] lists the edges (next, weight) leaving node n. Edges go one way.
- fn dijkstra(graph: &[Vec<(usize, u32)>], start: usize) -> Vec<Option<u32>> returns, for every node, Some(the length of the shortest path from start), or None if there's no path.
- Use a BinaryHeap of Reverse((distance, node)) so the closest node comes out first.

Examples:
- For [[(1, 4), (2, 1)], [(3, 1)], [(1, 2), (3, 5)], [], []] from node 0, the result is [Some(0), Some(3), Some(1), Some(4), None].

Edge cases: the start node's distance is Some(0). A longer path with more edges wins when its total weight is smaller.

## Hints

- Push Reverse((distance, node)) so the closest node pops first.
- Skip a popped entry if its distance is larger than the best known.
- Relax each edge, pushing improved distances.

## Explanation

is_some_and and is_none_or keep the Option logic readable. Dijkstra is the classic use of a priority queue and appears in routing, networking and game AI.
