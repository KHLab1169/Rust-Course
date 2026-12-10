use std::env;
use std::fs;

fn main() {
    fs::write("poem.txt", "I'm nobody! Who are you?\nAre you nobody, too?\nThen there's a pair of us - don't tell!\nHow dreary to be somebody!\n").unwrap();

    let args: Vec<String> = vec!["minigrep".into(), "body".into(), "poem.txt".into()];   // env::args().collect()
    let query = &args[1];
    let file_path = &args[2];
    println!("Searching for {query:?} in {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    for line in contents.lines() {
        if line.contains(query.as_str()) {
            println!("{line}");
        }
    }
}