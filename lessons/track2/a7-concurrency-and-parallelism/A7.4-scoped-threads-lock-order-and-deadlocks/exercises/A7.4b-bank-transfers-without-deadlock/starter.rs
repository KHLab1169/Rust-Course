use std::sync::Mutex;

#[derive(Debug, PartialEq)]
pub enum TransferError {
    SameAccount,
    NoSuchAccount,
    InsufficientFunds,
}

pub struct Bank {
    accounts: Vec<Mutex<u64>>,
}

impl Bank {
    pub fn new(balances: &[u64]) -> Self {
        todo!()
    }

    pub fn balance(&self, id: usize) -> Option<u64> {
        todo!()
    }

    pub fn total(&self) -> u64 {
        todo!()
    }

    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        todo!()
    }
}
