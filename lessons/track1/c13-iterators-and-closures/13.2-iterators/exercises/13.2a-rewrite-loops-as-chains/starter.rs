fn sum_odd_squares() -> u32 {
    let mut total = 0;
    for n in 1..100 {
        if n % 2 == 1 {
            total += n * n;
        }
    }
    total
}

fn longest_word(s: &str) -> Option<&str> {
    let mut best: Option<&str> = None;
    for w in s.split_whitespace() {
        let longer = match best {
            Some(b) => w.len() > b.len(),
            None => true,
        };
        if longer {
            best = Some(w);
        }
    }
    best
}

fn word_lengths(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for w in s.split_whitespace() {
        out.push(w.len());
    }
    out
}

fn main() {
    let s = "iterators make loops declarative";
    println!("{} {:?} {:?}", sum_odd_squares(), longest_word(s), word_lengths(s));
}
