# Flatten nested if lets

notice_for in the starter works, but it nests three ifs. Rewrite it as one if with a let chain.

Specification:
- User, find(id) and notify(email) are written for you.
- fn notice_for(id: u32) -> Option<String> returns Some(notify(&email)) when find(id) finds a user, the user has an email, and the email ends with "@example.com". Otherwise it returns None.
- Write it as one if let ... && let ... && ... chain: no if inside another if.

Examples:
- notice_for(1) is Some("notifying noor@example.com").

Edge cases: notice_for(2) (no email), notice_for(3) (another domain) and notice_for(4) (no user) are all None.

## Hints

- Join the conditions with && after each let.
- The final plain condition can go in the same chain.
- Let chains need edition 2024, which new Cargo projects use.

## Explanation

Three levels of nesting become one condition. Names bound earlier in the chain, such as user, are available in the later conditions and in the body.
