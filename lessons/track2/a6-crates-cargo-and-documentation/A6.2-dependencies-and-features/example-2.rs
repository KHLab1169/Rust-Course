#[cfg(feature = "json")]
fn render(rows: &[(&str, u32)]) -> String {
    let items: Vec<String> = rows.iter().map(|(k, v)| format!("{{\"name\":\"{k}\",\"qty\":{v}}}")).collect();
    format!("[{}]", items.join(","))
}

#[cfg(not(feature = "json"))]
fn render(rows: &[(&str, u32)]) -> String {
    rows.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n")
}

fn main() {
    let rows = [("tea", 12), ("cake", 3)];
    println!("json feature enabled? {}", cfg!(feature = "json"));
    println!("{}", render(&rows));
}