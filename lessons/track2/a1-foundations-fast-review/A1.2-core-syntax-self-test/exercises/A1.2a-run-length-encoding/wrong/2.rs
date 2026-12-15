fn rle(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let mut count = 1;
        while chars.peek() == Some(&c) {
            chars.next();
            count += 1;
        }
        out.push(c);
        if count > 1 {
            out.push_str(&count.to_string());
        }
    }
    out
}

fn main() {
    println!("{}", rle("aaabccdddd"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cases() {
        assert_eq!(rle("aaabccdddd"), "a3b1c2d4");
        assert_eq!(rle(""), "");
        assert_eq!(rle("z"), "z1");
    }
}
