# Weekly challenge: A generic maximum and a trait with a default

This challenge mixes chapter 10: a generic function with a bound, returning a reference, and a trait with a default method.

Specification:
- largest(list) works for any T: PartialOrd and returns Option<&T>: the first largest item, or None for an empty slice.
- The trait Describe has name(&self) -> String (required) and describe(&self) -> String with a default body returning "This is NAME."
- Implement Describe for Dog (name is its field) using the default describe, and for Robot overriding describe to return "Beep. I am MODEL."

Examples:
- largest(&[3, 9, 2]) is Some(&9); largest(&["pear", "apple"]) is Some(&"pear")
- Dog { name: "Rex".to_string() }.describe() is "This is Rex."

## Hints

- list.first()? returns None early for an empty slice, otherwise a reference to the first item.
- Compare references with >: PartialOrd works through &T.
- A default method can call required ones: format!("This is {}.", self.name()).

## Explanation

Returning Option<&T> avoids copying and handles the empty case honestly. A default method written once in the trait serves every type that doesn't override it, while Robot shows overriding is just writing the method again.
