mod shop {
    pub mod pricing {
        pub fn with_tax(cents: u32) -> u32 {
            cents + super::tax::amount(cents)        // relative path to a sibling module
        }
    }

    mod tax {
        pub fn amount(cents: u32) -> u32 {
            cents * 15 / 100
        }
    }

    pub mod model {
        #[derive(Debug)]
        pub struct Item {
            pub name: String,
            pub cents: u32,
        }
    }

    pub use self::model::Item;                       // re-export: shop::Item
}

use std::collections::HashMap as Stock;             // as: a shorter local name
use shop::pricing;                                   // functions: import the module
use shop::Item;                                      // types: import the item (via the re-export)

fn dollars(cents: u32) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

fn main() {
    let item = Item { name: String::from("teapot"), cents: 2499 };
    let total = pricing::with_tax(item.cents);
    println!("{} costs {} with tax", item.name, dollars(total));
    println!("absolute path works too: {}", crate::shop::pricing::with_tax(100));

    let mut stock = Stock::new();
    stock.insert("teapot", 3);
    println!("teapots in stock: {}", stock["teapot"]);
}