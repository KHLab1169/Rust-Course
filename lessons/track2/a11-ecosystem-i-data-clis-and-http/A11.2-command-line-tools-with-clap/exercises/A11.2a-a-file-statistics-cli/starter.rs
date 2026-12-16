#[derive(Debug, PartialEq)]
pub struct Stats<'a> {
    pub lines: usize,
    pub longest: Vec<&'a str>,
}

pub fn stats(text: &str, top: usize) -> Stats<'_> {
    todo!()
}

fn main() {
    println!("{:?}", stats("one\nthree\nsix or so\n", 2));
}
