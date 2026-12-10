# Flatten nested if lets

Rewrite this with a let chain: if let Some(user) = find(id) { if let Some(email) = user.email { if email.ends_with("@example.com") { notify(email) } } }.

## Hints

- Join the conditions with && after each let.
- The final plain condition can go in the same chain.
- Requires edition 2024, which new Cargo projects use.

## Explanation

Three levels of nesting become one condition. Names bound earlier in the chain, such as user, are available in the later conditions and in the body.

## Checklist

- Rewrite this with a let chain: if let Some(user) = find(id) { if let Some(email) = user.email { if email.ends_with("@example.com") { notify(email) } } }
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
