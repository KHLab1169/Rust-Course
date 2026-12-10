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

pub fn ignore_case_from_env() -> bool {
    std::env::var("IGNORE_CASE").is_ok()   // set to anything means on
}

fn main() {
    if ignore_case_from_env() {
        eprintln!("(case-insensitive mode)");   // goes to stderr
    }
    for line in search_case_insensitive("rUsT", "Rust:\nTrust me.\nno") {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_insensitive() {
        assert_eq!(vec!["Rust:", "Trust me."], search_case_insensitive("rUsT", "Rust:\nTrust me.\nno"));
    }
}