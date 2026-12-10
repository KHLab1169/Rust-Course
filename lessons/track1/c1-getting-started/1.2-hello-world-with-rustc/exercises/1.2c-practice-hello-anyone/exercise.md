# Practice: Hello, anyone

Write greeting(name) that returns a greeting for name.

Specification:
- name is text (a &str).
- Return a String in the form Hello, NAME!

Examples:
- greeting("Ada") returns "Hello, Ada!"
- greeting("Grace Hopper") returns "Hello, Grace Hopper!"

Edge cases: the name is used exactly as given, spaces included.

## Hints

- format! works like println!, but gives the text back instead of printing it.
- A name can go straight inside the braces: {name}.
- The comma after Hello and the ! at the end are part of the text the tests expect.

## Explanation

format! builds the text with the same placeholders as println!. Because it is the last line and has no semicolon, its String becomes the function's result.
