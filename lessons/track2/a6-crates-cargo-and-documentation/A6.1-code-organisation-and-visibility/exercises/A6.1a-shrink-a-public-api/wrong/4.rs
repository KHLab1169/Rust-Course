mod billing {
    pub struct Invoice {
        id: u32,          // private: an invoice never changes its number, so reading it is enough
        total_cents: u64, // private: set once in new(), so the label and the tax always agree with it
    }

    // private: how tax is worked out may change, and callers only need the result in label()
    fn tax(cents: u64) -> u64 {
        cents * 15 / 100
    }

    // pub: any caller who shows an amount needs the same format
    pub fn money(cents: u64) -> String {
        format!("${}.{:02}", cents / 100, cents % 100)
    }

    // private: the format of the code is a detail of label()
    fn internal_code(id: u32) -> String {
        format!("INV-{id:05}")
    }

    impl Invoice {
        pub fn new(id: u32, total_cents: u64) -> Self {
            Invoice { id, total_cents: total_cents + tax(total_cents) }
        }

        pub fn id(&self) -> u32 {
            self.id
        }

        pub fn label(&self) -> String {
            format!("{} {}", internal_code(self.id), money(self.total_cents + tax(self.total_cents)))
        }
    }
}

fn main() {
    let invoice = billing::Invoice::new(7, 999);
    println!("{} {}, or {} before tax", invoice.id(), invoice.label(), billing::money(999));
}
