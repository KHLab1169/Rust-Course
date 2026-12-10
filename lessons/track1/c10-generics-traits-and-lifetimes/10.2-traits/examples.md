# Examples for 10.2

## Worked example: A Summary trait

A trait lists methods a type promises to have. &impl Summary is shorthand for a generic T: Summary bound. You can implement a trait for a type only if the trait or the type is defined in your crate (the orphan rule), which stops two crates from fighting over the same implementation.

## Example 1: A Summary trait with a default method and bounds

Article overrides `summarize`, while Post relies on the default, which calls Post's own `author`. `notify` accepts anything that implements Summary; `headline_and_full` needs both Summary and Display, stated in a `where` clause, so it accepts the Post but would reject the Article, which has no Display.

## Example 2: The orphan rule

Neither `Display` nor `Vec` belongs to this crate, so implementing one for the other is refused. Without this rule, two crates could implement the same trait for the same type differently and nobody could tell which one applies. The standard workaround is a newtype: `struct Numbers(Vec<i32>);` is yours, so it can implement `Display`.
