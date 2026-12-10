# Pretty-print the expression

Add a to_string-like method show(&self) -> String to the Expr enum that prints fully parenthesised infix notation, such as (-(2 + 3) * 4).

## Hints

- Match self the same way eval does.
- Num prints the number; Add prints format!("({} + {})", a.show(), b.show()).
- Neg prints format!("-{}", e.show()).

## Explanation

Implementing std::fmt::Display instead of show would let you write println!("{e}"), a good extension to try.

## Checklist

- Add a to_string-like method show(&self) -> String to the Expr enum that prints fully parenthesised infix notation, such as (-(2 + 3) * 4)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
