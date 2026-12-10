pub mod bank {
    pub struct Account {
        pub owner: String,
        balance: i64,
    }

    impl Account {
        pub fn new(owner: &str) -> Self {
            todo!()
        }

        pub fn deposit(&mut self, amount: i64) {
            todo!()
        }

        pub fn withdraw(&mut self, amount: i64) -> Result<(), String> {
            todo!()
        }

        pub fn balance(&self) -> i64 {
            todo!()
        }
    }
}
