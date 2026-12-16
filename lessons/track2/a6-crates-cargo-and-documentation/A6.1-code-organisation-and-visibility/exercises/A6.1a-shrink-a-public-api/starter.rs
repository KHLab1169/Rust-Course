mod billing {
    pub struct Invoice {
        pub id: u32,
        pub total_cents: u64,
    }

    pub fn tax(cents: u64) -> u64 {
        cents * 15 / 100
    }

    pub fn money(cents: u64) -> String {
        format!("${}.{:02}", cents / 100, cents % 100)
    }

    pub fn internal_code(id: u32) -> String {
        format!("INV-{id:05}")
    }

    impl Invoice {
        pub fn label(&self) -> String {
            format!("{} {}", internal_code(self.id), money(self.total_cents + tax(self.total_cents)))
        }
    }
}

fn main() {
    let invoice = billing::Invoice { id: 7, total_cents: 999 };
    println!("{} {}", invoice.id, invoice.label());
}
