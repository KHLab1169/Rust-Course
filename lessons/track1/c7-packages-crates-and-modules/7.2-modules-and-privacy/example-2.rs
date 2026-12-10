mod bank {
    pub struct Account {
        pub owner: String,
        balance: i64,
    }

    impl Account {
        pub fn open(owner: &str) -> Account {
            Account { owner: owner.to_string(), balance: 0 }
        }
    }
}

fn main() {
    let mut account = bank::Account::open("Ada");
    account.balance = 1_000_000;
    println!("{}", account.owner);
}