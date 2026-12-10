use std::collections::HashMap;

fn parse_line(line: &str) -> Result<(&str, u32), String> {
    let (name, score) = line.split_once(':').ok_or(format!("missing ':' in {line:?}"))?;
    let score = score.trim().parse::<u32>().map_err(|e| format!("{name}: {e}"))?;
    Ok((name.trim(), score))
}

fn best<'a>(scores: &'a HashMap<&str, u32>) -> Option<(&'a str, u32)> {
    scores.iter().max_by_key(|(_, s)| **s).map(|(n, s)| (*n, *s))
}

fn main() {
    let input = String::from("ada: 91\nben: 78\ncy oops\nada: 95\ndee: x");
    let mut scores: HashMap<&str, u32> = HashMap::new();
    let mut errors = Vec::new();
    for line in input.lines() {
        match parse_line(line) {
            Ok((name, score)) => {
                let entry = scores.entry(name).or_insert(0);
                *entry = (*entry).max(score);
            }
            Err(e) => errors.push(e),
        }
    }
    let label = if errors.is_empty() { "clean" } else { "with problems" };
    println!("parsed {} people {label}: {errors:?}", scores.len());
    if let Some((name, score)) = best(&scores) {
        println!("best: {name} with {score}");
    }
    let total: u32 = scores.values().sum();
    let average = total as f64 / scores.len() as f64;
    println!("average best score: {average:.1}");
}