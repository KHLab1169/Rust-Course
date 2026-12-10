# Practice: Borrow to read, borrow to change

Write count_char(text, c) that borrows text to read it, and capitalise_first(s) that borrows a String mutably and changes it in place.

Specification:
- count_char(text: &str, c: char) -> usize counts occurrences of c.
- capitalise_first(s: &mut String) upper-cases the first character; it returns nothing.

Examples:
- count_char("banana", 'a') returns 3
- after capitalise_first(&mut s) with s = "rust", s is "Rust"

Edge cases: capitalise_first on an empty String leaves it empty; "élan" becomes "Élan".

## Hints

- count_char only reads, so &str is enough: loop with for x in text.chars() and add 1 to a counter each time x == c.
- capitalise_first changes the caller's String, so it takes &mut String. An empty String has no first letter: check s.is_empty() and return early. Then s.remove(0) takes the first letter out of s and gives it to you as a char.
- Store the new text with *s = format!("{}{s}", first.to_uppercase()), which puts the capital in front of what is left. to_uppercase() can give more than one letter (ß becomes SS), and format! prints them all.

## Explanation

A shared reference lets the function read without taking ownership; a mutable reference lets it change the caller's String, and the caller writes &mut s to show that. Working with chars rather than bytes keeps accented letters intact.
