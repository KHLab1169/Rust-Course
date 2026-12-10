# Practice: Users with struct update syntax

Define a struct User and two functions.

Specification:
- User (given) has the public fields name: String, email: String, active: bool, logins: u32, and derives Debug, Clone and PartialEq.
- new_user(name, email) returns an active user with 0 logins, using the field init shorthand.
- deactivated(user) takes a User and returns a copy with active set to false, using struct update syntax (..user).

Examples:
- new_user("Ada".into(), "ada@example.com".into()).active is true

Edge cases: deactivated keeps the name, email and logins.

## Hints

- When a variable has the same name as the field, User { name, email, ... } is enough.
- ..user fills in every field you didn't list from user.
- deactivated takes user by value, so it can move the Strings into the new User.

## Explanation

Field init shorthand removes repetition, and struct update syntax states "like this one, except...". Because ..user moves the Strings, the original user can't be used afterwards, which is why deactivated takes ownership.
