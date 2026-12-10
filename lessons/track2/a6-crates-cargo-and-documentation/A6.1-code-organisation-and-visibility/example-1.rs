mod shop {
    pub mod orders {
        #[derive(Debug)]
        pub struct Order {
            pub id: u32,
            pub(crate) total_cents: u32,          // the crate can read it; library users can't
            notes: Vec<String>,                   // private to `orders`
        }

        impl Order {
            pub fn new(id: u32) -> Self {
                Order { id, total_cents: 0, notes: vec![] }
            }
            pub fn add_item(&mut self, cents: u32) {
                self.total_cents += cents;
                self.notes.push(format!("+{cents}"));
                super::audit::record(self.id);
            }
            pub fn history(&self) -> &[String] {
                &self.notes
            }
        }

        pub(super) fn reset_counters() -> &'static str {    // only the parent module may call this
            "counters reset"
        }
    }

    mod audit {
        pub(super) fn record(order_id: u32) {               // sibling modules under `shop` may call this
            let _ = order_id;
        }
    }

    pub(crate) fn admin_reset() -> &'static str {
        orders::reset_counters()                             // allowed: `shop` is the parent of `orders`
    }

    pub mod prelude {
        pub use super::orders::Order;
    }
}

use shop::prelude::*;

fn main() {
    let mut order = Order::new(7);
    order.add_item(450);
    order.add_item(325);
    println!("order {} total {} history {:?}", order.id, order.total_cents, order.history());
    println!("{}", shop::admin_reset());
}