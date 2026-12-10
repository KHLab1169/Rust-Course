//! # my_math
//!
//! A collection of utilities to make maths easier.

/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// let answer = my_math::add_one(5);
/// assert_eq!(6, answer);
/// ```
///
/// # Panics
///
/// Panics if `x` is `i32::MAX`, because the result would overflow.
pub fn add_one(x: i32) -> i32 {
    x.checked_add(1).expect("add_one overflowed")
}

#[cfg(test)]
mod tests {
    #[test]
    fn adds() {
        assert_eq!(super::add_one(1), 2);
    }
}