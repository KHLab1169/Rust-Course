#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries_but_no_express() {
        assert_eq!(shipping_cost(1000, false, 0), 500);
        assert_eq!(shipping_cost(1001, false, 0), 700);
        assert_eq!(shipping_cost(800, false, 10000), 0);
        assert_eq!(shipping_cost(800, false, 9999), 500);
    }
}
