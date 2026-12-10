pub mod bank {
    pub struct Account {
        pub owner: String,
        balance: i64,
    }

    impl Account {
        pub fn new(owner: &str) -> Self {
            Account { owner: owner.to_string(), balance: 0 }
        }

        pub fn deposit(&mut self, amount: i64) {
            self.balance += amount;
        }

        pub fn withdraw(&mut self, amount: i64) -> Result<(), String> {
            self.balance -= amount;
            if self.balance < 0 {
                return Err(String::from("insufficient funds"));
            }
            Ok(())
        }

        pub fn balance(&self) -> i64 {
            self.balance
        }
    }
}
