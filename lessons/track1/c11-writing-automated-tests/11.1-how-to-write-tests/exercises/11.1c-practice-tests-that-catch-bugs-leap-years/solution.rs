#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisible_by_four_is_leap() {
        assert!(is_leap_year(2024));
    }

    #[test]
    fn not_divisible_by_four_is_common() {
        assert!(!is_leap_year(2023));
    }

    #[test]
    fn century_is_common() {
        assert!(!is_leap_year(1900));
    }

    #[test]
    fn every_400_years_is_leap() {
        assert!(is_leap_year(2000));
    }
}