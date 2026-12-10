# Practice: Paths, use and re-exports

Write nested modules for unit conversion and re-export the most used function at the top.

Specification:
- pub mod units contains pub mod length with km_to_miles(km: f64) -> f64 (multiply by 0.621371) and pub mod weight with kg_to_lb(kg: f64) -> f64 (multiply by 2.20462).
- Add pub use units::length::km_to_miles; at the top level so callers can write km_to_miles directly.
- Also add pub fn marathon_miles() -> f64 at the top level that converts 42.195 km using a use declaration inside the function body.

Examples:
- units::weight::kg_to_lb(10.0) is about 22.05
- km_to_miles(5.0) is about 3.107

Edge cases: both paths, units::length::km_to_miles and km_to_miles, give the same result.

## Hints

- Nested modules are written inside each other's braces.
- pub use makes a name available at a new path as part of your public API.
- Inside a function, use crate::units::length; brings the module into that scope only.

## Explanation

Re-exports let you organise code one way internally and present a shorter, friendlier path to users. A use inside a function keeps the import close to the only code that needs it.
