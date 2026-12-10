mod restaurant {
    pub mod front_of_house {
        pub fn add_to_waitlist(name: &str) -> String {
            format!("{name} added ({})", seat_estimate())
        }
        fn seat_estimate() -> &'static str {        // private helper
            "about 10 minutes"
        }
    }

    pub mod back_of_house {
        pub struct Breakfast {
            pub toast: String,
            seasonal_fruit: String,                  // private: chosen by the chef
        }

        impl Breakfast {
            pub fn summer(toast: &str) -> Breakfast {
                Breakfast { toast: String::from(toast), seasonal_fruit: String::from("peaches") }
            }
            pub fn describe(&self) -> String {
                format!("{} toast with {}", self.toast, self.seasonal_fruit)
            }
        }

        pub enum Appetizer {
            Soup,
            Salad,
        }
    }
}

use restaurant::back_of_house::{Appetizer, Breakfast};

fn main() {
    println!("{}", restaurant::front_of_house::add_to_waitlist("Ada"));
    let mut meal = Breakfast::summer("rye");
    meal.toast = String::from("wheat");               // pub field: allowed
    println!("{}", meal.describe());
    for a in [Appetizer::Soup, Appetizer::Salad] {
        println!("{}", match a { Appetizer::Soup => "soup", Appetizer::Salad => "salad" });
    }
}