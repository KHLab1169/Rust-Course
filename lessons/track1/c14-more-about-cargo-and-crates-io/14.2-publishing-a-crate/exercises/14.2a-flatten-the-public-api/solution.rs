pub use kinds::PrimaryColor;
pub use utils::mix;

pub mod kinds {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum PrimaryColor {
        Red,
        Yellow,
        Blue,
    }
}

pub mod utils {
    use crate::kinds::PrimaryColor;

    pub fn mix(a: PrimaryColor, b: PrimaryColor) -> &'static str {
        use PrimaryColor::*;
        match (a, b) {
            (Red, Yellow) | (Yellow, Red) => "orange",
            (Yellow, Blue) | (Blue, Yellow) => "green",
            (Red, Blue) | (Blue, Red) => "purple",
            _ => "the same colour",
        }
    }
}

fn main() {
    println!("{}", mix(PrimaryColor::Blue, PrimaryColor::Yellow));
}