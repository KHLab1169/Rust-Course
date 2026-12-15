macro_rules! html {
    ($text:literal) => { String::from($text) };
    ($tag:ident { $($inner:tt)* }) => {
        format!("<{0}>{1}</{0}>", stringify!($tag), html!(@items $($inner)*))
    };
    (@items) => { String::new() };
    (@items $text:literal $($rest:tt)*) => {
        format!("{}{}", $text, html!(@items $($rest)*))
    };
    (@items $tag:ident { $($inner:tt)* } $($rest:tt)*) => {
        format!("{}{}", html!($tag { $($inner)* }), html!(@items $($rest)*))
    };
}

fn main() {
    println!("{}", html!(div { p { "Hello" } p { "World" } }));
}

#[cfg(test)]
mod tests {
    #[test]
    fn nests() {
        assert_eq!(html!(ul { li { "a" } li { "b" } }), "<ul><li>a</li><li>b</li></ul>");
        assert_eq!(html!("plain"), "plain");
    }
}
