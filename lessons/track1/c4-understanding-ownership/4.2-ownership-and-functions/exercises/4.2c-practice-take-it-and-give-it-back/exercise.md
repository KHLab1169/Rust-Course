# Practice: Take it and give it back

Write add_signature(text, name) that takes ownership of a String, appends a signature, and returns it.

Specification:
- text is a String (owned); name is a &str.
- Append a newline, two dashes, a space and the name: "\n-- Ada".
- Return the same String, without creating a new one with format!.

Examples:
- add_signature("Hi".to_string(), "Ada") returns "Hi\n-- Ada"

Edge cases: empty text gives "\n-- Ada".

## Hints

- Mark the parameter mut to change it: mut text: String.
- push_str appends a &str to a String in place.
- Return text at the end to give ownership back to the caller.

## Explanation

Taking ownership and returning the value is how a function can change a String without borrowing it. Pushing onto the existing String reuses its memory; format! would allocate a new one, which the pointer test detects.
