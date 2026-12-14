use std::collections::HashMap;

fn build(commands: &[&str]) -> HashMap<String, Vec<String>> {
    let mut dir: HashMap<String, Vec<String>> = HashMap::new();
    for cmd in commands {
        let words: Vec<&str> = cmd.split_whitespace().collect();
        if let ["Add", dept, "to", name] = words.as_slice() {
            dir.entry(dept.to_string()).or_default().push(name.to_string());
        }
    }
    dir
}

fn listing(dir: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut depts: Vec<&String> = dir.keys().collect();
    depts.sort();
    let mut lines = Vec::new();
    for d in depts {
        let mut people = dir[d].clone();
        people.sort();
        lines.push(format!("{d}: {}", people.join(", ")));
    }
    lines
}

fn main() {
    let dir = build(&["Add Sally to Engineering", "Add Amir to Sales", "Add Bob to Engineering"]);
    for line in listing(&dir) {
        println!("{line}");
    }
}
