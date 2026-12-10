pub fn longest_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut best = &text[0..0];
    let mut start = 0;
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            if i - start >= best.len() {
                best = &text[start..i];
            }
            start = i + 1;
        }
    }
    if text.len() - start > best.len() {
        best = &text[start..];
    }
    best
}
