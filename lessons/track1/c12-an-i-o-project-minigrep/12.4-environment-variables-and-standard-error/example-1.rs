pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }
    results
}

pub struct Config {
    pub query: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build_with(query: &str, env_value: Option<&str>) -> Config {
        Config { query: query.to_string(), ignore_case: env_value.is_some() }   // real code: env::var("IGNORE_CASE").is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEXT: &str = "Rust:\nsafe, fast, productive.\nTrust me.\nÉCOLE de rustiques";

    #[test]
    fn case_sensitive() {
        assert_eq!(search("rust", TEXT), vec!["Trust me.", "ÉCOLE de rustiques"]);
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(search_case_insensitive("rUsT", TEXT), vec!["Rust:", "Trust me.", "ÉCOLE de rustiques"]);
    }

    #[test]
    fn unicode_lowercasing() {
        assert_eq!(search_case_insensitive("école", TEXT), vec!["ÉCOLE de rustiques"]);
    }

    #[test]
    fn config_reads_the_flag() {
        assert!(Config::build_with("x", Some("1")).ignore_case);
        assert!(!Config::build_with("x", None).ignore_case);
    }
}