pub fn acronym(phrase: &str) -> String {
    let mut out = String::new();
    for word in phrase.split([' ', '-']) {
        for c in word.chars() {
            if c.is_alphabetic() {
                for up in c.to_uppercase() {
                    out.push(up);
                }
                break; // only the first letter of each word
            }
        }
    }
    out
}

pub fn truncate_chars(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_string();
    }
    let mut out = String::new();
    for c in s.chars().take(n) {
        out.push(c);
    }
    out.push('…');
    out
}