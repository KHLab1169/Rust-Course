struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    fn into_report(self) -> String {
        format!("{}: {}", self.owner, self.balance)
    }
}

fn main() {
    let acc = Account { owner: String::from("Noor"), balance: 70 };
    let report = acc.into_report();
    println!("{report}");
    // println!("{}", acc.balance); // error: value used after move
}