# A typestate request builder

Build a request builder where url() must be called before send() exists, using NoUrl and HasUrl marker types. Header calls are allowed in both states.

Specification:
- The marker types NoUrl and HasUrl, and struct RequestBuilder<S> { url: Option<String>, headers: Vec<(String, String)>, _s: PhantomData<S> }, are written for you.
- RequestBuilder::new() starts with no url and no headers, in the NoUrl state; url(self, u) moves to HasUrl and keeps the headers.
- header(self, k, v) adds a header in either state.
- send(&self) exists only for HasUrl, and returns "GET <url> with <n> headers".

Examples:
- RequestBuilder::new().header("Accept", "json").url("https://example.com").header("X-Test", "1").send() is "GET https://example.com with 2 headers".

Edge cases: RequestBuilder::new().send() doesn't compile: there is no send in the NoUrl state.

## Hints

- Implement header once for every S with impl<S> RequestBuilder<S>.
- send exists only in impl RequestBuilder<HasUrl>.
- url builds a new RequestBuilder<HasUrl>, moving self.headers into it.

## Explanation

The unwrap inside send is safe because the type guarantees url was set. Typestate builders are common in Rust HTTP, database and embedded libraries.
