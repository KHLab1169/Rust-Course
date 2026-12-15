# Money arithmetic

Implement Add, Sub and Mul<i64> for a Money(i64) type that counts cents, plus Display, so you can write Money(1999) * 3 + Money(500).

Specification:
- #[derive(Debug, Clone, Copy, PartialEq)] struct Money(i64) holds an amount in cents: it's written for you.
- Money + Money and Money - Money give a Money; Money * i64 multiplies by a quantity. There's no Money * Money.
- Display shows dollars and two-digit cents, with a minus sign in front for a negative amount.

Examples:
- Money(1999) * 3 + Money(500) is Money(6497), which displays as "$64.97".
- (Money(100) - Money(250)).to_string() is "-$1.50".

Edge cases: Money(5) displays as "$0.05" and Money(-50) as "-$0.50".

## Hints

- impl Mul<i64> for Money { type Output = Money; fn mul(self, n: i64) -> Money { Money(self.0 * n) } }
- In Display, work with self.0.abs(), and write the sign separately.
- {:02} pads the cents to two digits.

## Explanation

Mul<i64> shows why Add has a default type parameter, Rhs = Self, the right-hand side can be a different type. Implementing Money * Money is deliberately left out because multiplying two amounts of money has no meaning.
