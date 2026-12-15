pub trait Transport {
    fn get(&self, url: &str) -> Result<String, String>;
}

pub fn fetch_with_retry(t: &impl Transport, url: &str, attempts: u32) -> Result<String, String> {
    let mut last = Err(String::from("no attempts made"));
    for _ in 0..=attempts {
        last = t.get(url);
        if last.is_ok() {
            break;
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Flaky { calls: Cell<u32>, failures: u32 }
    impl Transport for Flaky {
        fn get(&self, _url: &str) -> Result<String, String> {
            self.calls.set(self.calls.get() + 1);
            if self.calls.get() <= self.failures { Err("503".into()) } else { Ok("body".into()) }
        }
    }

    #[test]
    fn succeeds_after_two_failures() {
        let t = Flaky { calls: Cell::new(0), failures: 2 };
        assert_eq!(fetch_with_retry(&t, "u", 5), Ok("body".into()));
        assert_eq!(t.calls.get(), 3);
    }

    #[test]
    fn gives_up() {
        let t = Flaky { calls: Cell::new(0), failures: 10 };
        assert!(fetch_with_retry(&t, "u", 3).is_err());
        assert_eq!(t.calls.get(), 3);
    }
}
