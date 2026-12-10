#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_to_1000_g_costs_500() {
        assert_eq!(shipping_cost(1000, false, 0), 500);
    }

    #[test]
    fn each_started_500_g_adds_200() {
        assert_eq!(shipping_cost(1001, false, 0), 700);
        assert_eq!(shipping_cost(1500, false, 0), 700);
        assert_eq!(shipping_cost(1501, false, 0), 900);
    }

    #[test]
    fn express_doubles() {
        assert_eq!(shipping_cost(2000, true, 0), 1800);
    }

    #[test]
    fn free_from_10000_cents() {
        assert_eq!(shipping_cost(800, false, 10000), 0);
        assert_eq!(shipping_cost(800, false, 9999), 500);
    }

    #[test]
    fn express_is_never_free() {
        assert_eq!(shipping_cost(800, true, 20000), 1000);
    }
}