struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    fn new(owner: &str) -> Self {
        todo!()
    }

    fn deposit(&mut self, amount: i64) {
        todo!()
    }

    fn withdraw(&mut self, amount: i64) -> bool {
        todo!()
    }

    fn balance(&self) -> i64 {
        todo!()
    }
}

fn main() {
    let mut acc = Account::new("Noor");
    acc.deposit(100);
    println!("withdraw 30: {}", acc.withdraw(30));
    println!("withdraw 500: {}", acc.withdraw(500));
    println!("{} has {}", acc.owner, acc.balance());
}
