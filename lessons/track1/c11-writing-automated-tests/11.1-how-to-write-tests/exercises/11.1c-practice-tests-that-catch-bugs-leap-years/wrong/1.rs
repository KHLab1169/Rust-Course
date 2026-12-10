#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2023));
    }
}
