use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn merge_sorted(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            out.push(a[i]);
            i += 1;
        } else {
            out.push(b[j]);
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

pub fn first_index(items: &[i32], target: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, items.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if items[mid] < target {
            lo = mid + 1;
        } else {
            return Some(mid);
        }
    }
    (lo < items.len() && items[lo] == target).then_some(lo)
}

pub fn top_k(items: &[u32], k: usize) -> Vec<u32> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for &x in items {
        heap.push(Reverse(x));
        if heap.len() > k {
            heap.pop();
        }
    }
    let mut out: Vec<u32> = heap.into_iter().map(|Reverse(x)| x).collect();
    out.sort_unstable_by(|a, b| b.cmp(a));
    out
}
