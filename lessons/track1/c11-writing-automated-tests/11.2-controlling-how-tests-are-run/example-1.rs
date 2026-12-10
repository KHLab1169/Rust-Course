pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_primes() {
        println!("this print is captured because the test passes");
        let mut found = Vec::new();
        for n in 1..30 {
            if is_prime(n) {
                found.push(n);
            }
        }
        assert_eq!(found, vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }

    #[test]
    fn one_and_zero_are_not_prime() {
        assert!(!is_prime(0) && !is_prime(1));
    }

    #[test]
    #[ignore = "slow: checks a large number"]
    fn big_prime() {
        assert!(is_prime(1_000_000_007));
    }
}