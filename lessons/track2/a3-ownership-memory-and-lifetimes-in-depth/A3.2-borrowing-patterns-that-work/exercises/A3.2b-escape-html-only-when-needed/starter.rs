use std::borrow::Cow;

fn escape_html(s: &str) -> Cow<'_, str> {
    todo!()
}

fn main() {
    println!("{}", escape_html("plain text"));
    println!("{}", escape_html("<b>\"bold\" & brave</b>"));
}
