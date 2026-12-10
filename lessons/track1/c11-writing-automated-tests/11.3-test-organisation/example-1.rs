mod pricing {
    pub fn total_with_tax(cents: u32) -> u32 {
        cents + tax(cents)
    }

    fn tax(cents: u32) -> u32 {                   // private: not part of the API
        (cents * 15 + 50) / 100                       // 15%, rounded to the nearest cent
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn private_tax_rounds_to_nearest_cent() {
            assert_eq!(tax(10), 2);                   // 1.5 cents rounds up
            assert_eq!(tax(13), 2);                   // 1.95 rounds to 2
            assert_eq!(tax(3), 0);                    // 0.45 rounds down
        }

        #[test]
        fn public_total() {
            assert_eq!(total_with_tax(1000), 1150);
        }
    }
}

pub use pricing::total_with_tax;