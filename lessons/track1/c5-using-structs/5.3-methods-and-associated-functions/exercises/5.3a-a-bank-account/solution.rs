struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    fn new(owner: &str) -> Self {
        Self { owner: owner.to_string(), balance: 0 }
    }

    fn deposit(&mut self, amount: i64) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: i64) -> bool {
        if amount <= self.balance {
            self.balance -= amount;
            true
        } else {
            false
        }
    }

    fn balance(&self) -> i64 {
        self.balance
    }
}

fn main() {
    let mut acc = Account::new("Noor");
    acc.deposit(100);
    println!("withdraw 30: {}", acc.withdraw(30));
    println!("withdraw 500: {}", acc.withdraw(500));
    println!("{} has {}", acc.owner, acc.balance());
}