use std::collections::HashMap;
use std::thread;

/// How many items each thread gets, so that `threads` chunks cover all of `len` (never 0).
fn chunk_size(len: usize, threads: usize) -> usize {
    len.div_ceil(threads.max(1)).max(1)
}

pub fn parallel_sum(data: &[u64], threads: usize) -> u64 {
    let size = chunk_size(data.len(), threads);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn count_into(counts: &mut HashMap<String, usize>, doc: &str) {
    for piece in doc.split_whitespace() {
        let word = piece.trim_matches(|c: char| c.is_ascii_punctuation()).to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
}

pub fn word_counts(docs: &[&str], threads: usize) -> HashMap<String, usize> {
    let size = chunk_size(docs.len(), threads);
    let partials: Vec<HashMap<String, usize>> = thread::scope(|s| {
        let handles: Vec<_> = docs
            .chunks(size)
            .map(|chunk| {
                s.spawn(move || {
                    let mut counts = HashMap::new();
                    for doc in chunk {
                        count_into(&mut counts, doc);
                    }
                    counts
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut total = HashMap::new();
    for part in partials {
        for (word, n) in part {
            *total.entry(word).or_insert(0) += n;
        }
    }
    total
}