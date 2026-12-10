use std::collections::HashMap;

fn build(commands: &[&str]) -> HashMap<String, Vec<String>> {
    let mut dir: HashMap<String, Vec<String>> = HashMap::new();
    for cmd in commands {
        let words: Vec<&str> = cmd.split_whitespace().collect();
        if let ["Add", name, "to", dept] = words.as_slice() {
            dir.entry(dept.to_string()).or_default().push(name.to_string());
        }
    }
    dir
}

fn main() {
    let dir = build(&["Add Sally to Engineering", "Add Amir to Sales", "Add Bob to Engineering"]);
    let mut depts: Vec<_> = dir.keys().collect();
    depts.sort();
    for d in depts {
        let mut people = dir[d].clone();
        people.sort();
        println!("{d}: {}", people.join(", "));
    }
}