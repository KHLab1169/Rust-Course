use std::collections::HashMap;

type Counts = HashMap<String, usize>;

fn add_doc(mut counts: Counts, doc: &str) -> Counts {
    todo!()
}

fn merge(mut a: Counts, b: Counts) -> Counts {
    todo!()
}

fn main() {
    // One thread's work at a time. In your project, rayon's fold and reduce call the same two functions.
    let first = ["Rust is fast", "and fun"].into_iter().fold(Counts::new(), add_doc);
    let second = ["rust is safe"].into_iter().fold(Counts::new(), add_doc);
    let total = merge(first, second);
    println!("rust: {}, fast: {}", total["rust"], total["fast"]);
}
