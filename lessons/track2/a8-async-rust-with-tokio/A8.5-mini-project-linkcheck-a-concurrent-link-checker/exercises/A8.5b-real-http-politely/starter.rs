/// In your project this is the Status of your linkcheck library.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ok(u16),
    Broken(u16),
    Failed(String),
    TimedOut,
}

pub fn status_for(code: u16) -> Status {
    todo!()
}

pub fn find_urls(text: &str) -> Vec<String> {
    todo!()
}

fn main() {
    let page = r##"<a href="https://a.test/x">a</a> <a href="#top">top</a>"##;
    println!("{:?}", find_urls(page));
    println!("{:?} {:?}", status_for(200), status_for(404));
}
