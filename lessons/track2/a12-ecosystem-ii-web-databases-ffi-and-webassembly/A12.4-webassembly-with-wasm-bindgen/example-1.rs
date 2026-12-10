/// Statistics for a piece of markdown: words, headings and estimated reading time.
#[derive(Debug, PartialEq)]
pub struct Stats {
    pub words: usize,
    pub headings: usize,
    pub minutes: usize,
}

pub fn analyse(markdown: &str) -> Stats {
    let mut words = 0;
    let mut headings = 0;
    let mut in_code = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if line.starts_with('#') {
            headings += 1;
        }
        words += line.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count();
    }
    Stats { words, headings, minutes: words.div_ceil(200).max(1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_and_headings() {
        let s = analyse("# Title\n\nHello wasm world.\n\n## Next\n- one item");
        assert_eq!(s, Stats { words: 7, headings: 2, minutes: 1 });   // "#" alone is not a word
    }

    #[test]
    fn ignores_code_blocks_and_symbols() {
        let s = analyse("Intro text\n```\nlet x = 1;\n```\n* - --");
        assert_eq!(s.words, 2);
    }

    #[test]
    fn reading_time_rounds_up() {
        let long = "word ".repeat(401);
        assert_eq!(analyse(&long).minutes, 3);
    }
}