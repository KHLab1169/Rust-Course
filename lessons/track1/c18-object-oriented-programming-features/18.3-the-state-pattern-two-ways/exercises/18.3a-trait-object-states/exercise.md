# Trait-object states

Implement the book's run-time version: Post with state Option<Box<dyn State>> and states Draft, PendingReview and Published, where content returns an empty string unless the post is published.

## Hints

- trait State { fn request_review(self: Box<Self>) -> Box<dyn State>; fn approve(self: Box<Self>) -> Box<dyn State>; fn content<'a>(&self, _p: &'a Post) -> &'a str { "" } }
- Use self.state.take() to move the old state out before replacing it.
- Published overrides content to return &post.content.

## Explanation

self: Box<Self> lets a state consume itself and return the next one. Option plus take is the standard trick for moving a value out of a field you only have &mut access to.

## Checklist

- Implement the book's run-time version: Post with state Option<Box<dyn State>> and states Draft, PendingReview and Published, where content returns an empty string unless the post is published
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
