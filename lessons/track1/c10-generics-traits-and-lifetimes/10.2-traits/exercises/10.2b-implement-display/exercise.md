# Implement Display

Implement std::fmt::Display for a Money { cents: i64 } struct so it prints like $12.05 (and -$3.10 for negatives). Use it with println!("{}", m) and to_string().

## Hints

- impl fmt::Display for Money { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { ... } }
- Split cents into dollars with / 100 and the rest with % 100, using abs() for the sign.
- write!(f, "{sign}${}.{:02}", ...) pads the cents to two digits.

## Explanation

Implementing Display gives you to_string for free through a blanket implementation in the standard library, impl<T: Display> ToString for T. Storing money as whole cents avoids the rounding problems of floats.

## Checklist

- Implement std::fmt::Display for a Money { cents: i64 } struct so it prints like $12.05 (and -$3.10 for negatives)
- Use it with println!("{}", m) and to_string()
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
