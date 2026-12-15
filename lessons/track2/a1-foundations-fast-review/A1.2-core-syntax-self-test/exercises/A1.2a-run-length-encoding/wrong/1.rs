fn rle(s: &str) -> String {
    let mut out = String::new();
    let mut current: Option<char> = None;
    let mut count = 0;
    for c in s.chars() {
        if Some(c) == current {
            count += 1;
        } else {
            if let Some(p) = current {
                out.push(p);
                out.push_str(&count.to_string());
            }
            current = Some(c);
            count = 1;
        }
    }
    out
}

fn main() {
    println!("{}", rle("aaabccdddd"));
}
