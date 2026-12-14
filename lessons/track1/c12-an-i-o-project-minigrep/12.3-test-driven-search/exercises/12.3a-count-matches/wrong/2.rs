pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}

pub fn count(query: &str, contents: &str) -> usize {
    search(&query.to_lowercase(), &contents.to_lowercase()).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_matching_lines() {
        let text = "a cat\na dog\nanother cat";
        assert_eq!(count("cat", text), 2);
        assert_eq!(count("bird", text), 0);
    }
}
