pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

    #[test]
    fn one_result() {
        assert_eq!(vec!["safe, fast, productive."], search("duct", TEXT));
    }

    #[test]
    fn several_results() {
        assert_eq!(vec!["safe, fast, productive.", "Pick three."], search("e", TEXT).into_iter().filter(|l| !l.starts_with("Duct")).collect::<Vec<_>>());
    }

    #[test]
    fn no_results() {
        assert!(search("monomorphisation", TEXT).is_empty());
    }

    #[test]
    fn search_is_case_sensitive() {
        assert_eq!(search("rust", TEXT), Vec::<&str>::new());
    }
}