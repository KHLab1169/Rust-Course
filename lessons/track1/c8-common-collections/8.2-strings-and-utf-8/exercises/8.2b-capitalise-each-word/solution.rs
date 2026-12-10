fn title_case(s: &str) -> String {
    let mut out = String::new();
    for word in s.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut first = true;
        for c in word.chars() {
            if first {
                for upper in c.to_uppercase() {
                    out.push(upper);
                }
                first = false;
            } else {
                for lower in c.to_lowercase() {
                    out.push(lower);
                }
            }
        }
    }
    out
}

fn main() {
    println!("{}", title_case("hELLO wORLD from rust"));
}