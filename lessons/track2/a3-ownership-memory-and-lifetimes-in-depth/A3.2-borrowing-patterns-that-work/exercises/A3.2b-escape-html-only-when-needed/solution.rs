use std::borrow::Cow;

fn escape_html(s: &str) -> Cow<'_, str> {
    if !s.contains(|c| matches!(c, '<' | '>' | '&' | '"')) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    Cow::Owned(out)
}

fn main() {
    println!("{}", escape_html("plain text"));
    println!("{}", escape_html("<b>\"bold\" & brave</b>"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn borrows_when_clean() {
        assert!(matches!(escape_html("hello"), Cow::Borrowed(_)));
        assert_eq!(escape_html("a<b"), "a&lt;b");
    }
}