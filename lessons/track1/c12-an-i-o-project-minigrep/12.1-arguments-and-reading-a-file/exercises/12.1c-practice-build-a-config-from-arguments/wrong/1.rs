#[derive(Debug, PartialEq)]
pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, String> {
        if args.len() < 2 {
            return Err(String::from("not enough arguments"));
        }
        let ignore_case = match args.get(3) {
            None => false,
            Some(option) => {
                if option == "-i" {
                    true
                } else {
                    return Err(format!("unknown option: {option}"));
                }
            }
        };
        Ok(Config { query: args[1].clone(), file_path: args[2].clone(), ignore_case })
    }
}
