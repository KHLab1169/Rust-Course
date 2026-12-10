# thiserror for libraries

Derive Display, Error and From with thiserror, transparent wrapping, and why libraries should expose typed errors rather than anyhow.

## Idea

Writing `Display`, `Error` and `From` by hand is repetitive, and **thiserror** generates exactly that code from attributes, with no run-time cost and no trace in your public API. `#[derive(Debug, thiserror::Error)]` on the enum, then on each variant: `#[error("line {line}: expected a number")]` provides the Display message (fields can be interpolated), `#[source]` marks the underlying error for `source()`, and **`#[from]`** additionally generates the `From` impl so `?` converts automatically. `#[error(transparent)]` forwards both message and source to a wrapped error, useful for "other" variants.

thiserror is meant for **libraries** (and for modules inside applications that want typed errors). Libraries should expose **typed errors** because their callers need to make decisions: is the failure retryable? did the user give bad input? A library that returns `Box<dyn Error>` or a string forces callers to parse messages, which breaks every time the wording changes.

A common refinement is `#[non_exhaustive]` on public error enums, so the library can add variants later without a breaking change (callers must then include a catch-all arm). Keep variants meaningful to the caller, not a mirror of every internal function.

## How

- `#[derive(Debug, thiserror::Error)] pub enum MyError { ... }`.
- `#[error("message {field}")]` for Display; `{0}` for tuple fields; `{source}` to include the cause (usually avoid).
- `#[from]` generates From (and implies `#[source]`); `#[source]` alone for source without From.
- `#[error(transparent)]` to wrap another error entirely.
- Libraries expose typed errors; consider `#[non_exhaustive]`.

## Common mistakes

**Returning `Box<dyn Error>` or strings from library APIs.** Callers can't react to specific failures.

**Including `{source}` in messages.** The chain then repeats it. Let `source()` carry the cause.

**A variant for every internal function.** Model what the caller needs to distinguish.

## Key points

- thiserror derives Display, Error and From from attributes, at no run-time cost.
- `#[error]`, `#[source]`, `#[from]` and `transparent` cover most needs.
- Libraries expose typed errors so callers can decide what to do.
- `#[non_exhaustive]` leaves room to add variants.
