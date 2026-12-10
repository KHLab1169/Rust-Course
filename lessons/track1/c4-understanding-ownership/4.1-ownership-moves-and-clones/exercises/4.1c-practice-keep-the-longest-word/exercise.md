# Practice: Keep the longest word

Write longest(words) that takes ownership of a vector of Strings and returns the longest one, moving it out instead of cloning it.

Specification:
- words is a Vec<String>; return a String.
- If several are equally long, return the first.
- An empty vector returns an empty String.
- Don't call clone.

Examples:
- longest(vec!["tea", "coffee", "milk"] as Strings) returns "coffee"

Edge cases: longest(vec![]) returns "".

## Hints

- for word in words takes each String out of the vector by value.
- Assigning best = word moves the String; nothing is copied.
- Use > so an equally long later word doesn't replace the first.

## Explanation

Because the function owns the vector, it can move a String out of it for free. The vector is consumed by the for loop, so the moved-out values can't be used twice; the compiler checks that for you.
