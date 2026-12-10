mod billing {
    pub struct Invoice {
        id: u32,          // private: set only through new()
        total_cents: u64, // private: invariants (non-negative, tax rules) live here
    }

    fn tax(cents: u64) -> u64 { cents * 15 / 100 } // private: a policy detail

    impl Invoice {
        pub fn new(id: u32, total_cents: u64) -> Self { Invoice { id, total_cents } }
        pub fn id(&self) -> u32 { self.id }
        pub fn label(&self) -> String {
            format!("INV-{:05} {}", self.id, money(self.total_cents + tax(self.total_cents)))
        }
    }

    pub fn money(cents: u64) -> String { // pub: useful to every caller
        format!("${}.{:02}", cents / 100, cents % 100)
    }
}

fn main() {
    let inv = billing::Invoice::new(7, 999);
    println!("{} {}", inv.id(), inv.label());
}