mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("added to waitlist");
        }
    }
}

mod back_of_house {
    pub struct Breakfast {
        pub toast: String,          // public field
        seasonal_fruit: String,     // private field
    }
    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast { toast: String::from(toast), seasonal_fruit: String::from("peaches") }
        }
        pub fn fruit(&self) -> &str { &self.seasonal_fruit }
    }
    pub enum Appetizer { Soup, Salad } // variants of a pub enum are public
}

fn main() {
    front_of_house::hosting::add_to_waitlist();
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");
    // meal.seasonal_fruit = String::from("blueberries"); // error: private field
    println!("{} toast with {}", meal.toast, meal.fruit());
    let _a = back_of_house::Appetizer::Soup;
}