fn has_word(line: &str, query: &str) -> bool {
    for (i, _) in line.match_indices(query) {
        let before = line[..i].chars().last();
        let after = line[i + query.len()..].chars().next();
        let starts_word = match before {
            Some(c) => !c.is_alphanumeric(),
            None => true,
        };
        let ends_word = match after {
            Some(c) => !c.is_alphanumeric(),
            None => true,
        };
        if starts_word && ends_word {
            return true;
        }
    }
    false
}

pub fn search_words<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    let mut found = Vec::new();
    for (i, line) in contents.lines().enumerate() {
        if has_word(line, query) {
            found.push((i + 1, line));
        }
    }
    found
}