# A typestate request builder

Build an HttpRequest builder where url() must be called before send() can exist, using NoUrl and HasUrl marker types. Header calls are allowed in both states.

## Hints

- struct RequestBuilder<S> { url: Option<String>, headers: Vec<(String, String)>, _s: PhantomData<S> }
- Implement header for every S with impl<S> RequestBuilder<S>.
- send exists only in impl RequestBuilder<HasUrl>.

## Explanation

The unwrap inside send is safe because the type guarantees url was set. Typestate builders are common in Rust HTTP, database and embedded libraries.

## Checklist

- Build an HttpRequest builder where url() must be called before send() can exist, using NoUrl and HasUrl marker types
- Header calls are allowed in both states
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
