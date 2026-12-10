use std::collections::HashMap;

pub fn counts(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word.to_lowercase()).or_insert(0);
        *count += 1;
    }
    map
}

pub fn most_common(text: &str) -> Option<(String, usize)> {
    let mut best: Option<(String, usize)> = None;
    for (word, count) in counts(text) {
        let better = match &best {
            None => true,
            Some((w, c)) => count > *c || (count == *c && word > *w),
        };
        if better {
            best = Some((word, count));
        }
    }
    best
}
