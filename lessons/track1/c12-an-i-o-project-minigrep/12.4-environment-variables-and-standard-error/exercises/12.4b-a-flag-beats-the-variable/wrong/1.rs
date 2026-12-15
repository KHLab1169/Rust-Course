pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(args: &[String], env_ignore: bool) -> Result<Config, &'static str> {
        let mut flag = false;
        let mut positional: Vec<&String> = Vec::new();
        if args.len() > 1 && (args[1] == "-i" || args[1] == "--ignore-case") {
            flag = true;
        }
        for a in &args[1..] {
            if !a.starts_with('-') {
                positional.push(a);
            }
        }
        if positional.len() < 2 {
            return Err("usage: minigrep [-i] QUERY FILE");
        }
        Ok(Config {
            query: positional[0].clone(),
            file_path: positional[1].clone(),
            ignore_case: flag || env_ignore,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for s in v {
            out.push(s.to_string());
        }
        out
    }

    #[test]
    fn flag_turns_it_on() {
        let c = Config::build(&args(&["mg", "-i", "to", "poem.txt"]), false).unwrap();
        assert!(c.ignore_case);
        assert_eq!(c.query, "to");
    }

    #[test]
    fn off_by_default() {
        let c = Config::build(&args(&["mg", "to", "poem.txt"]), false).unwrap();
        assert!(!c.ignore_case);
    }

    #[test]
    fn needs_two_positional() {
        assert!(Config::build(&args(&["mg", "-i", "to"]), false).is_err());
    }
}
