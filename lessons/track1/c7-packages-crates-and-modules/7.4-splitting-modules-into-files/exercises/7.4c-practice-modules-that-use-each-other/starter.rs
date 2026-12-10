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
                todo!()
            }
        }
    }

    pub fn total_value(items: &[item::Item]) -> f64 {
        todo!()
    }
}
