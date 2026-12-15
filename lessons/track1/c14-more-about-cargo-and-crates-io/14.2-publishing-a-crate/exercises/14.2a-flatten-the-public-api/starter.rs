// Re-export PrimaryColor and mix here, with pub use.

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
        todo!()
    }
}

fn main() {
    // This line works once the re-exports are in place.
    // println!("{}", mix(PrimaryColor::Blue, PrimaryColor::Yellow));
}
