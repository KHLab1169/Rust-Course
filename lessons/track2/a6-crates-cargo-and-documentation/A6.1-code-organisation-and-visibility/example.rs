mod billing {
    pub struct Invoice { pub id: u32, pub(crate) total_cents: u64 }

    pub(crate) fn tax(cents: u64) -> u64 { cents * 15 / 100 }   // whole crate only

    pub mod format {
        pub fn money(cents: u64) -> String { format!("${}.{:02}", cents / 100, cents % 100) }
        pub(super) fn internal_code(id: u32) -> String { format!("INV-{id:05}") } // parent only
    }

    impl Invoice {
        pub fn label(&self) -> String {
            format!("{} {}", format::internal_code(self.id), format::money(self.total_cents + tax(self.total_cents)))
        }
    }
}

pub mod prelude {                     // one import for the common items
    pub use crate::billing::format::money;
    pub use crate::billing::Invoice;
}

use prelude::*;

fn main() {
    let inv = Invoice { id: 42, total_cents: 10_000 };
    println!("{} / {}", inv.label(), money(250));
}