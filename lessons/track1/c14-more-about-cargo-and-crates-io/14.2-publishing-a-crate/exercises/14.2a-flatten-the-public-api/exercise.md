# Flatten the public API

In the starter, PrimaryColor sits in a kinds module and mix in a utils module. Write mix, then re-export both at the top so users write PrimaryColor and mix directly.

Specification:
- pub mod kinds holds pub enum PrimaryColor { Red, Yellow, Blue }, and pub mod utils holds pub fn mix(a: PrimaryColor, b: PrimaryColor) -> &'static str: both are written for you.
- mix returns "orange" for red and yellow, "green" for yellow and blue, and "purple" for red and blue, in either order, and "the same colour" for two of the same.
- At the top of the file, pub use lines re-export PrimaryColor and mix, so main can call mix(PrimaryColor::Blue, PrimaryColor::Yellow).
- Keep both modules: the re-exports are what makes the names short.

Examples:
- mix(PrimaryColor::Blue, PrimaryColor::Yellow) returns "green"

Edge cases: the order doesn't matter: mix(PrimaryColor::Yellow, PrimaryColor::Blue) is also "green".

## Hints

- Write pub use kinds::PrimaryColor; and pub use utils::mix; at the top level.
- In mix, match on the pair (a, b); a pattern such as (Red, Yellow) | (Yellow, Red) covers both orders.
- use PrimaryColor::*; inside mix lets the patterns say Red instead of PrimaryColor::Red.

## Explanation

The internal modules stay organised for you, while users see a flat, simple API, and cargo doc shows the re-exports on the front page.
