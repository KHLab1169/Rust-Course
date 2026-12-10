use std::env;

fn main() {
    let ignore_case = env::var("IGNORE_CASE").is_ok();
    println!("IGNORE_CASE set? {ignore_case}");
    match env::var("HOME_OF_THE_BRAVE") {
        Ok(v) => println!("value: {v}"),
        Err(e) => eprintln!("error: HOME_OF_THE_BRAVE: {e}"),
    }
    println!("result line 1");
    eprintln!("warning: 1 file skipped");
    println!("result line 2");
}