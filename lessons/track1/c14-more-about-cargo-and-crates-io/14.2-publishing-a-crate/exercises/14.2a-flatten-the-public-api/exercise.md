# Flatten the public API

Inside a single file, create a crate layout with mod kinds { pub enum PrimaryColor { Red, Yellow, Blue } } and mod utils { pub fn mix(...) }, then re-export both at the top so users write PrimaryColor and mix directly.

## Hints

- Write pub use kinds::PrimaryColor; and pub use utils::mix; at the top level.
- mix can take two PrimaryColor values and return a &'static str such as "green".
- Call mix from main through the re-exported names.

## Explanation

The internal modules stay organised for you, while users see a flat, simple API, and cargo doc shows the re-exports on the front page.

## Checklist

- Inside a single file, create a crate layout with mod kinds { pub enum PrimaryColor { Red, Yellow, Blue } } and mod utils { pub fn mix(...) }
- Re-export both at the top so users write PrimaryColor and mix directly
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
