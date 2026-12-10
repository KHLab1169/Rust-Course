#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_prices() {
        assert_eq!(shipping_cost(800, false, 0), 500);
        assert_eq!(shipping_cost(800, true, 0), 1000);
        assert_eq!(shipping_cost(3000, false, 0), 1300);
    }
}
