use std::collections::HashMap;

pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let mut clean = String::new();
        for c in word.chars() {
            if c.is_alphanumeric() {
                clean.push(c);
            }
        }
        let word = clean.to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

pub fn top_word(text: &str) -> Option<String> {
    let mut best_word: Option<String> = None;
    let mut best_count = 0;
    for (word, count) in word_counts(text) {
        let better = match &best_word {
            None => true,
            Some(best) => count > best_count || (count == best_count && word > *best),
        };
        if better {
            best_word = Some(word);
            best_count = count;
        }
    }
    best_word
}
