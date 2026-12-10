pub mod kinds {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum PrimaryColor {
        Red,
        Yellow,
        Blue,
    }

    #[derive(Debug, PartialEq)]
    pub enum SecondaryColor {
        Orange,
        Green,
        Purple,
    }
}

pub mod utils {
    use crate::kinds::{PrimaryColor, SecondaryColor};

    pub fn mix(a: PrimaryColor, b: PrimaryColor) -> Option<SecondaryColor> {
        use PrimaryColor::*;
        match (a, b) {
            (Red, Yellow) | (Yellow, Red) => Some(SecondaryColor::Orange),
            (Yellow, Blue) | (Blue, Yellow) => Some(SecondaryColor::Green),
            (Red, Blue) | (Blue, Red) => Some(SecondaryColor::Purple),
            _ => None,
        }
    }
}

pub use self::kinds::{PrimaryColor, SecondaryColor};
pub use self::utils::mix;

fn main() {
    // A user of the crate writes `use art::{PrimaryColor, mix};` thanks to the re-exports.
    use PrimaryColor::*;
    for (a, b) in [(Red, Yellow), (Blue, Yellow), (Blue, Red), (Red, Red)] {
        println!("{a:?} + {b:?} = {:?}", mix(a, b));
    }
}