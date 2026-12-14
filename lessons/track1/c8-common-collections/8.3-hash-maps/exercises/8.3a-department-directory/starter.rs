use std::collections::HashMap;

fn build(commands: &[&str]) -> HashMap<String, Vec<String>> {
    todo!()
}

fn listing(dir: &HashMap<String, Vec<String>>) -> Vec<String> {
    todo!()
}

fn main() {
    let dir = build(&["Add Sally to Engineering", "Add Amir to Sales", "Add Bob to Engineering"]);
    for line in listing(&dir) {
        println!("{line}");
    }
}
