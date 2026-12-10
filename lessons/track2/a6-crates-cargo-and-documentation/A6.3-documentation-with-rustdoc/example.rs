#![warn(missing_docs)]
//! Tools for parsing durations such as `"1h30m"`.

/// Parses a duration like `"1h30m"` or `"45s"` into seconds.
///
/// See also [`format_secs`] for the reverse direction.
///
/// # Errors
///
/// Returns an error message if a number is missing or a unit is unknown.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), String> {
/// # use durations::parse_secs;
/// assert_eq!(parse_secs("1h30m")?, 5400);
/// assert!(parse_secs("10x").is_err());
/// # Ok(())
/// # }
/// ```
pub fn parse_secs(s: &str) -> Result<u64, String> {
    let mut total = 0;
    let mut num = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            num.push(c);
            continue;
        }
        let n: u64 = num.parse().map_err(|_| format!("missing number before {c}"))?;
        num.clear();
        total += n * match c {
            'h' => 3600,
            'm' => 60,
            's' => 1,
            _ => return Err(format!("unknown unit {c}")),
        };
    }
    Ok(total)
}

/// Formats seconds as `"XhYmZs"`, the inverse of [`parse_secs`].
pub fn format_secs(secs: u64) -> String {
    format!("{}h{}m{}s", secs / 3600, secs % 3600 / 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        assert_eq!(parse_secs(&format_secs(3725)).unwrap(), 3725);
    }
}