# The state pattern, two ways

Implement a blog post workflow with trait-object states that change at run time, then re-implement it with separate types so invalid transitions cannot even compile.

## Idea

The **state pattern** models something that moves through states, with behaviour depending on the current state. The Book's example is a blog post: a draft, then pending review, then published; only a published post shows its content. The object-oriented version stores the state as a trait object, `state: Option<Box<dyn State>>`, and each state struct implements methods like `request_review(self: Box<Self>) -> Box<dyn State>` that return the next state. The `Post` delegates to its state. Adding a state means adding a struct, and states encapsulate their own rules.

The Rust-flavoured alternative **encodes states as types**: `DraftPost`, `PendingReviewPost` and `Post` are separate structs, and transitions are methods that **consume** one and return another: `draft.request_review()` returns a `PendingReviewPost`, whose `approve()` returns a `Post`. Only `Post` has a `content()` method, so calling it on a draft is not a run-time "empty string" but a **compile error**. This "typestate" approach moves rule violations from run time to compile time.

Both are valid. Trait objects suit states chosen at run time (loaded from a database, many states, frequent additions); typestates suit workflows whose order is fixed and where mistakes should be impossible to compile.

## How

- OOP version: `Option<Box<dyn State>>`; state methods take `self: Box<Self>` and return the next state.
- `Option::take()` moves the state out so it can be replaced.
- Typestate version: one struct per state; transitions consume `self` and return the next type.
- Methods exist only on the states where they are valid.
- Choose run-time flexibility (trait objects) or compile-time guarantees (types).

## Common mistakes

**Run-time state checks for workflows with a fixed order.** Typestates make illegal transitions impossible to compile.

**Typestates for states chosen at run time.** You can't pick a type from database data; use trait objects or enums.

**Forgetting `Option::take` when replacing a boxed state.** You cannot move out of a field without it.

## Key points

- The state pattern delegates behaviour to the current state object.
- Trait-object states are flexible and checked at run time.
- Typestates encode states as types; invalid transitions become compile errors.
- Pick the approach by whether states are fixed in code or decided at run time.
