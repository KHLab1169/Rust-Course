pub mod units {
    pub mod length {
        pub fn km_to_miles(km: f64) -> f64 {
            km / 0.621371
        }
    }

    pub mod weight {
        pub fn kg_to_lb(kg: f64) -> f64 {
            kg * 2.20462
        }
    }
}

pub use units::length::km_to_miles;

pub fn marathon_miles() -> f64 {
    use crate::units::length;
    length::km_to_miles(42.195)
}
