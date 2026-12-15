pub trait Transport {
    fn get(&self, url: &str) -> Result<String, String>;
}

pub fn fetch_with_retry(t: &impl Transport, url: &str, attempts: u32) -> Result<String, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    // struct Flaky { calls: Cell<u32>, failures: u32 }
    // impl Transport for Flaky { ... }
}
