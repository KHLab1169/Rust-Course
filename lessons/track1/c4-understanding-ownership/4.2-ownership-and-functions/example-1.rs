fn take_and_shout(text: String) -> String {
    text.to_uppercase()                   // consumes `text`, returns a new String
}

fn make_greeting(name: &str) -> String {
    format!("Hello, {name}!")             // ownership of the new String goes to the caller
}

fn double(n: i32) -> i32 {
    n * 2
}

fn store(log: &mut Vec<String>, entry: String) {
    log.push(entry);                      // the Vec now owns the entry
}

fn main() {
    let original = String::from("quiet please");
    let loud = take_and_shout(original);
    println!("{loud}");

    let greeting = make_greeting("Ada");
    println!("{greeting} ({} bytes)", greeting.len());

    let n = 21;
    println!("{} and n is still {n}", double(n));

    let mut log = Vec::new();
    store(&mut log, greeting);
    store(&mut log, String::from("second entry"));
    println!("log: {log:?}");
}