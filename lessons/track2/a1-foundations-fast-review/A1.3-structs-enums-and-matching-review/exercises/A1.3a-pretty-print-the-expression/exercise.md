# Pretty-print the expression

Add a show method to the Expr enum that writes the expression in fully parenthesised infix notation, such as (-(2 + 3) * 4).

Specification:
- enum Expr { Num(f64), Add(Box<Expr>, Box<Expr>), Mul(Box<Expr>, Box<Expr>), Neg(Box<Expr>) } is written for you.
- fn show(&self) -> String writes Num as the number (f64's to_string), Add as "(a + b)", Mul as "(a * b)", and Neg as "-" followed by the inner expression.

Examples:
- Mul(Neg(Add(Num(2.0), Num(3.0))), Num(4.0)) shows as "(-(2 + 3) * 4)".

Edge cases: Num(2.0) shows as "2" and Num(2.5) as "2.5". Neg(Num(1.0)) shows as "-1", with no parentheses of its own.

## Hints

- Match self, with one arm for each variant.
- Num prints the number; Add prints format!("({} + {})", a.show(), b.show()).
- Neg prints format!("-{}", e.show()).

## Explanation

Implementing std::fmt::Display instead of show would let you write println!("{e}"), a good extension to try.
