# Money arithmetic

Implement Add, Sub and Mul<i64> (multiplying by a quantity) for a Money(i64) of cents type, plus Display, so you can write Money(1999) * 3 + Money(500).

## Hints

- impl Mul<i64> for Money { type Output = Money; fn mul(self, n: i64) -> Money { Money(self.0 * n) } }
- Derive Debug, Clone, Copy and PartialEq for easy testing.
- Display divides by 100 for dollars and uses {:02} for cents.

## Explanation

Mul<i64> shows why Add has a default type parameter, Rhs = Self, the right-hand side can be a different type. Implementing Money * Money is deliberately left out because multiplying two amounts of money has no meaning.

## Checklist

- Implement Add, Sub and Mul<i64> (multiplying by a quantity) for a Money(i64) of cents type, plus Display, so you can write Money(1999) * 3 + Money(500)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
