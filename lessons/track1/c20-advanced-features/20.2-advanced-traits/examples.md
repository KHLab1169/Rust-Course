# Examples for 20.2

## Worked example: Add for Point, supertraits and newtype

Iterator uses an associated type (type Item) because a type has exactly one item type; a generic parameter would let one type implement the trait many times. The newtype Wrapper gets around the orphan rule at zero cost. When names clash, Trait::method(&value) picks the trait's version.

## Example 1: Operators, supertraits and a newtype

`impl Add for Point` used the default right-hand side (another Point), while `Mul<i32>` and `Add<Meters>` chose different ones. `OutlinePrint` could call `to_string()` because its supertrait guarantees Display. The `Csv` newtype implemented Display for what is really a `Vec<String>`, which the orphan rule would otherwise forbid.

## Example 2: Fully qualified syntax for same-named methods

Calling `person.fly()` picks the method defined directly on the type; `Pilot::fly(&person)` and `Wizard::fly(&person)` choose the trait versions. For associated functions without `self`, there is nothing to infer the type from, so `<Dog as Animal>::baby_name()` names both the type and the trait.
