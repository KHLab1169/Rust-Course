use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn dijkstra(graph: &[Vec<(usize, u32)>], start: usize) -> Vec<Option<u32>> {
    let mut dist: Vec<Option<u32>> = vec![None; graph.len()];
    let mut heap = BinaryHeap::new();
    dist[start] = Some(0);
    heap.push(Reverse((0u32, start)));
    while let Some(Reverse((d, node))) = heap.pop() {
        if dist[node].is_some_and(|best| d > best) {
            continue;
        }
        for &(next, w) in &graph[node] {
            let nd = d + w;
            if dist[next].is_none_or(|cur| nd < cur) {
                dist[next] = Some(nd);
                heap.push(Reverse((nd, next)));
            }
        }
    }
    dist
}

fn main() {
    let g = vec![vec![(1, 4), (2, 1)], vec![(3, 1)], vec![(1, 2), (3, 5)], vec![], vec![]];
    println!("{:?}", dijkstra(&g, 0));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortest() {
        let g = vec![vec![(1, 4), (2, 1)], vec![(3, 1)], vec![(1, 2), (3, 5)], vec![], vec![]];
        assert_eq!(dijkstra(&g, 0), vec![Some(0), Some(3), Some(1), Some(4), None]);
    }
}