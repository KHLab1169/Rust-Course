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
        todo!()
    }
    fn url(self, u: &str) -> RequestBuilder<HasUrl> {
        todo!()
    }
}

impl<S> RequestBuilder<S> {
    fn header(mut self, k: &str, v: &str) -> Self {
        todo!()
    }
}

impl RequestBuilder<HasUrl> {
    fn send(&self) -> String {
        todo!()
    }
}

fn main() {
    let r = RequestBuilder::new().header("Accept", "json").url("https://example.com").header("X-Test", "1");
    println!("{}", r.send());
    // RequestBuilder::new().send(); // error: no method named `send` found
}
