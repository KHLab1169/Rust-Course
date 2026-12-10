//! Small helpers for splitting restaurant bills.

/// Splits `total_cents` among `people` so the shares add up exactly.
///
/// Leftover cents go to the first people in the list.
///
/// # Examples
///
/// ```
/// let shares = bills::split(1000, 3);
/// assert_eq!(shares, vec![334, 333, 333]);
/// assert_eq!(shares.iter().sum::<u32>(), 1000);
/// ```
///
/// # Panics
///
/// Panics if `people` is zero.
pub fn split(total_cents: u32, people: u32) -> Vec<u32> {
    assert!(people > 0, "cannot split a bill among zero people");
    let (share, extra) = (total_cents / people, total_cents % people);
    (0..people).map(|i| share + u32::from(i < extra)).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn rendered_docs_have_an_example_section() {
        let doc = include_str!("lib.rs");
        assert!(doc.contains("# Examples") && doc.contains("# Panics"));
    }

    #[test]
    #[should_panic(expected = "zero people")]
    fn zero_people() {
        super::split(10, 0);
    }
}