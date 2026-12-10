pub mod inventory {
    pub const TAX_RATE: f64 = 0.15;

    pub mod item {
        pub struct Item {
            pub name: String,
            pub price: f64,
            pub qty: u32,
        }

        impl Item {
            pub fn price_with_tax(&self) -> f64 {
                self.price * (1.0 + super::TAX_RATE)
            }
        }
    }

    pub fn total_value(items: &[item::Item]) -> f64 {
        let mut total = 0.0;
        for i in items {
            total += i.price_with_tax() * f64::from(i.qty);
        }
        total
    }
}