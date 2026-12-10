macro_rules! html {
    (@acc [$($out:tt)*]) => { concat!($($out)*) };
    (@acc [$($out:tt)*] $tag:ident { $($inner:tt)* } $($rest:tt)*) => {
        html!(@acc [$($out)* "<", stringify!($tag), ">", html!(@acc [] $($inner)*), "</", stringify!($tag), ">",] $($rest)*)
    };
    (@acc [$($out:tt)*] $text:literal $($rest:tt)*) => {
        html!(@acc [$($out)* $text,] $($rest)*)
    };
    ($($input:tt)*) => { html!(@acc [] $($input)*) };
}

struct Page { parts: Vec<String> }
impl Page {
    fn new() -> Self { Page { parts: vec![] } }
    fn heading(mut self, t: &str) -> Self { self.parts.push(format!("<h1>{t}</h1>")); self }
    fn para(mut self, t: &str) -> Self { self.parts.push(format!("<p>{t}</p>")); self }
    fn render(&self) -> String { self.parts.concat() }
}

fn main() {
    const PAGE: &str = html! { h1 { "Menu" } ul { li { "tea" } li { "cake" } } p { "Open daily" } };
    println!("macro:   {PAGE}");
    println!("builder: {}", Page::new().heading("Menu").para("Open daily").render());
}