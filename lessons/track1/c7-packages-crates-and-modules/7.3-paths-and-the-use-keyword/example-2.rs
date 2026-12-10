mod reports {
    pub fn total() -> u32 {
        42
    }
}

use reports::total;

mod printing {
    pub fn show() {
        println!("{}", total());
    }
}

fn main() {
    printing::show();
}