#[derive(Debug)]
pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>, ignore_case: bool) -> Result<Config, &'static str> {
        args.next();                                         // skip the program name
        let query = args.next().ok_or("didn't get a query string")?;
        let file_path = args.next().ok_or("didn't get a file path")?;
        Ok(Config { query, file_path, ignore_case })
    }
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}

fn args(list: &[&str]) -> impl Iterator<Item = String> {
    list.iter().map(|s| s.to_string()).collect::<Vec<_>>().into_iter()     // stands in for env::args()
}

fn main() {
    println!("{:?}", Config::build(args(&["minigrep", "to", "poem.txt"]), false));
    println!("{:?}", Config::build(args(&["minigrep", "to"]), false));
    println!("{:?}", Config::build(args(&["minigrep"]), false));
    let text = "I'm nobody! Who are you?\nAre you nobody, too?\nHow public, like a frog";
    println!("{:?}", search("nobody", text));
}