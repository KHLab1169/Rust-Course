# Swap a pair

Write swap(pair) that takes a tuple of a number and its name, destructures it, and returns a new tuple with the two values in the opposite order.

Specification:
- pair is an (i32, String); return a (String, i32).
- Destructure the tuple into two variables, then build the new tuple from them.

Examples:
- swap((7, String::from("seven"))) returns (String::from("seven"), 7)
- swap((2, String::from("two"))) returns (String::from("two"), 2)

Edge cases: an empty name works too: swap((0, String::new())) returns (String::new(), 0).

## Hints

- Destructure the tuple with let (n, s) = pair;
- Build a new tuple with the values the other way round: (s, n).
- {:?} prints a tuple with its parentheses, so println!("{:?}", swap(...)) in main shows ("seven", 7).

## Explanation

Destructuring moves the String out of pair into s, and then into the tuple you return; the number is simply copied. Nothing is cloned: the same text changes places.
