#[derive(Debug, PartialEq)]
pub enum Outcome {
    Checked { url: String, ok: bool },
    Skipped(String),
}

pub async fn work(urls: impl Iterator<Item = String>, stopped: impl Fn() -> bool, check: impl AsyncFn(&str) -> bool) -> Vec<Outcome> {
    todo!()
}

pub fn exit_code(broken: usize, skipped: usize) -> i32 {
    todo!()
}
