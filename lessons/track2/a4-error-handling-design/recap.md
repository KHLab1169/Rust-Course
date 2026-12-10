# Recap: Error handling design

## Summary

- Model failures as an enum with one variant per case so callers can match and act.
- Implement Display for humans, Error with source for the cause chain, and From so ? converts.
- thiserror derives all of that and suits libraries.
- anyhow suits applications, adding context and printing whole chains; downcast when you must.

## Functions

| Call | What it does |
| --- | --- |
| impl std::error::Error for E | Make a type a standard error. |
| fn source(&self) | Return the underlying cause. |
| #[derive(thiserror::Error)] #[error("...")] | Derive Display and Error. |
| #[from] | Derive From and set the source. |
| anyhow::Result<T> | A Result with a catch-all error type. |
| .context("msg") / .with_context(\|\| ...) | Add what you were doing. |
| bail!("msg") | Return early with an error. |
| err.downcast_ref::<T>() | Recover a concrete error type. |

## Next

A05 deepens traits and generics, including type-level programming.
