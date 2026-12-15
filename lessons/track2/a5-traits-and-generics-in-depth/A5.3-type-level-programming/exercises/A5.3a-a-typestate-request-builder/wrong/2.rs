use std::marker::PhantomData;

struct NoUrl;
struct HasUrl;

struct RequestBuilder<S> {
    url: Option<String>,
    headers: Vec<(String, String)>,
    _s: PhantomData<S>,
}

impl RequestBuilder<NoUrl> {
    fn new() -> Self {
        RequestBuilder { url: None, headers: vec![], _s: PhantomData }
    }
    fn url(self, u: &str) -> RequestBuilder<HasUrl> {
        RequestBuilder { url: Some(u.into()), headers: self.headers, _s: PhantomData }
    }
}

impl<S> RequestBuilder<S> {
    fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.into(), v.into()));
        self
    }
}

impl RequestBuilder<HasUrl> {
    fn send(&self) -> String {
        format!("POST {} with {} headers", self.url.as_ref().unwrap(), self.headers.len())
    }
}

fn main() {
    let r = RequestBuilder::new().header("Accept", "json").url("https://example.com").header("X-Test", "1");
    println!("{}", r.send());
    // RequestBuilder::new().send(); // error: no method named `send` found
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds() {
        assert_eq!(RequestBuilder::new().url("u").send(), "GET u with 0 headers");
    }
}
