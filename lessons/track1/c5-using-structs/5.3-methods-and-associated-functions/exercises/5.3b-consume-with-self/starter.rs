struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    fn into_report(self) -> String {
        todo!()
    }
}

fn main() {
    let acc = Account { owner: String::from("Noor"), balance: 70 };
    let report = acc.into_report();
    println!("{report}");
}
