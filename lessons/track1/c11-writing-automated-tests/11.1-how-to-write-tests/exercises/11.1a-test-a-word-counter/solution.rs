pub fn word_count(s: &str) -> usize {
    s.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_text() {
        assert_eq!(word_count("the quick brown fox"), 4, "four plain words");
    }
    #[test]
    fn extra_spaces() {
        assert_eq!(word_count("  a   b "), 2, "extra spaces should not add words");
    }
    #[test]
    fn empty() {
        assert_eq!(word_count(""), 0, "an empty string has no words");
    }
    #[test]
    fn newlines() {
        assert_eq!(word_count("one\ntwo\n\nthree"), 3, "newlines separate words too");
    }
}