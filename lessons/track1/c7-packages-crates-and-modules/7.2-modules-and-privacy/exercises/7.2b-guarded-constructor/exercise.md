# Guarded constructor

Fill in an Email type whose only way in is parse, which accepts only strings containing @, and as_str, which reads it back.

Specification:
- In mod user, pub struct Email(String) is given: the type is public, but its field isn't, so code outside the module can't build an Email without parse.
- pub fn parse(s: &str) -> Option<Email> returns Some(Email) when s contains @, and None otherwise.
- pub fn as_str(&self) -> &str returns the address.

Examples:
- user::Email::parse("ada@example.com") returns Some, and as_str() on it gives "ada@example.com"
- user::Email::parse("not an email") returns None

Edge cases: parse("") is None.

## Hints

- s.contains('@') tells you whether to accept the text.
- Build the value inside the module with Email(s.to_string()); only code in mod user can do that.
- as_str borrows: &self.0 is the String inside, and it turns into a &str.

## Explanation

Because the field is private, every Email in the program went through parse, so the rest of the code can trust it contains @ without checking again. That's the point of a guarded constructor: the check lives in one place.
