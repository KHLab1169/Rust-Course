pub struct Config {
    pub query: String,
    pub file_path: String,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next(); // skip the program name
        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };
        let file_path = args.next().ok_or("Didn't get a file path")?;
        Ok(Config { query, file_path })
    }
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_from_iterator() {
        let args = ["mg", "to", "poem.txt"].into_iter().map(String::from);
        let c = Config::build(args).unwrap();
        assert_eq!((c.query.as_str(), c.file_path.as_str()), ("to", "poem.txt"));
    }
}