mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist(name: &str) -> String {
            format!("{name} is on the waitlist")
        }
        pub fn seat(name: &str) -> String {
            format!("{name} is seated")
        }
    }
}

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() -> Vec<String> {
    vec![hosting::add_to_waitlist("Ada"), hosting::seat("Ada")]
}

fn main() {
    for line in eat_at_restaurant() {
        println!("{line}");
    }
    println!("full path: {}", crate::front_of_house::hosting::seat("Ben"));
}