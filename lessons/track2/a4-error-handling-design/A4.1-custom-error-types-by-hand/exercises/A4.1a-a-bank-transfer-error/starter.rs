use std::collections::HashMap;
use std::fmt;

#[derive(Debug, PartialEq)]
enum TransferError {
    InsufficientFunds { needed: u64, available: u64 },
    AccountNotFound(String),
    SameAccount,
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for TransferError {}

fn transfer(accts: &mut HashMap<String, u64>, from: &str, to: &str, amount: u64) -> Result<(), TransferError> {
    todo!()
}

fn main() {
    let mut a = HashMap::from([("noor".to_string(), 20), ("sam".to_string(), 0)]);
    if let Err(e) = transfer(&mut a, "noor", "sam", 50) {
        println!("refused: {e}");
    }
}
