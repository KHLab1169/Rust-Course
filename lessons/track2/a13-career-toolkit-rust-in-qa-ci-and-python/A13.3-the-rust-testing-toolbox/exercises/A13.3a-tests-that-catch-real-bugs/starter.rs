#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_parcel() {
        assert_eq!(shipping_cost(800, false, 2000), 500);
    }
}
