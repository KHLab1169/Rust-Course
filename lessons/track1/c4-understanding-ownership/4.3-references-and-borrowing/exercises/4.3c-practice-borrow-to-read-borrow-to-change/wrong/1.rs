fn count_char(text: &str, c: char) -> usize {
    let mut count = 0;
    for x in text.chars() {
        if x != c {
            count += 1;
        }
    }
    count
}

fn capitalise_first(s: &mut String) {
    if s.is_empty() {
        return; // nothing to capitalise
    }
    let first = s.remove(0); // takes the first letter out of s
    *s = format!("{}{s}", first.to_uppercase());
}
