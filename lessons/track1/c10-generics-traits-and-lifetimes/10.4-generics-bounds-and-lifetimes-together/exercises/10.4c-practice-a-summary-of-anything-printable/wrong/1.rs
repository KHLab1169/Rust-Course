use std::fmt::Display;

pub fn summarise<T: Display>(items: &[T], max: usize) -> String {
    if items.is_empty() {
        return String::from("nothing");
    }
    let mut shown: Vec<String> = Vec::new();
    for item in items.iter().take(max) {
        shown.push(item.to_string());
    }
    let hidden = items.len().saturating_sub(max + 1);
    match (shown.is_empty(), hidden) {
        (true, n) => format!("{n} more"),
        (false, 0) => shown.join(", "),
        (false, n) => format!("{} and {n} more", shown.join(", ")),
    }
}
