use std::env;
use std::fs;

fn counts(contents: &str) -> String {
    format!("{} lines, {} words", contents.split('\n').count(), contents.split_whitespace().count())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[2];
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    println!("{}", counts(&contents));
    println!("{contents}");
}
