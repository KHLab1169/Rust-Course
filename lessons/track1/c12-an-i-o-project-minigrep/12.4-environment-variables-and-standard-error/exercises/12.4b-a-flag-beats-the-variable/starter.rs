pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(args: &[String], env_ignore: bool) -> Result<Config, &'static str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_turns_it_on() {
        // let c = Config::build(&args(&["mg", "-i", "to", "poem.txt"]), false).unwrap();
        // assert!(c.ignore_case);
    }
}
