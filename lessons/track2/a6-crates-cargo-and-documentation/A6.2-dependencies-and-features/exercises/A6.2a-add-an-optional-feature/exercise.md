# Add an optional feature

Add a "colors" feature to a small CLI that, when enabled, prints errors in red using the owo-colors crate as an optional dependency, and falls back to plain text otherwise. Show the build commands for both.

## Hints

- owo-colors = { version = "4", optional = true } and colors = ["dep:owo-colors"].
- Write two versions of one function, one with #[cfg(feature = "colors")] and one with #[cfg(not(feature = "colors"))].
- cargo run --features colors turns it on.

## Explanation

Optional dependencies keep the default build small and fast to compile. Test both configurations in CI, since code behind a feature flag is easy to break unnoticed.

## Checklist

- Add a "colors" feature to a small CLI that, when enabled, prints errors in red using the owo-colors crate as an optional dependency, and falls back to plain text otherwise
- Show the build commands for both
- You could explain each point out loud to someone else
