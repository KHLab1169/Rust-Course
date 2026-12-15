# Deref for a wrapper

Implement Deref to str for struct Name(String), so a Name can be passed to functions taking &str and can call str methods like len directly.

Specification:
- struct Name(String) is written for you, and so is shout(s: &str) -> String, which returns s in capitals.
- impl Deref for Name with type Target = str: deref returns the whole string inside the Name.
- Then n.len(), n.to_uppercase() and shout(&n) all work on a Name n.

Examples:
- For n = Name(String::from("noor")), shout(&n) is "NOOR" and n.len() is 4.

Edge cases: Name(String::from("Ada Lovelace")).len() is 12: the whole name, space included.

## Hints

- type Target = str;
- fn deref(&self) -> &str { &self.0 }
- Then name.len() and shout(&name) both work: &Name becomes &str by deref coercion.

## Explanation

Implementing Deref is meant for smart-pointer-like wrappers. Using it to fake inheritance between unrelated types is discouraged, because method lookups become surprising.
