use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    // args[0] is the program's own path
    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {query} in {file_path}");
    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");
    println!("With text:\n{contents}");
}