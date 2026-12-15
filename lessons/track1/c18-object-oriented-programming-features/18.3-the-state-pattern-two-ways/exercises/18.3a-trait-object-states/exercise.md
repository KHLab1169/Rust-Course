# Trait-object states

Implement the book's run-time version of the blog post workflow: a Post whose state is an Option<Box<dyn State>>, moving from Draft to PendingReview to Published.

Specification:
- Post, its methods, trait State and the three state structs are written for you. Write the three impl State blocks.
- Draft: request_review moves to PendingReview; approve does nothing.
- PendingReview: approve moves to Published; request_review does nothing.
- Published: neither method changes anything, and content returns the post's text.
- Post::content returns an empty string unless the post is published (the trait's default content).

Examples:
- A new post with the text "hello" has content "" as a draft and in review, and "hello" once approved.

Edge cases: approving a draft doesn't publish it: it must be reviewed first. A published post stays published.

## Hints

- A method that does nothing returns self, the Box it was given.
- A method that moves on returns a new state: Box::new(PendingReview).
- Only Published overrides content: fn content<'a>(&self, post: &'a Post) -> &'a str { &post.content }

## Explanation

self: Box<Self> lets a state consume itself and return the next one. Option plus take is the standard trick for moving a value out of a field you only have &mut access to.
