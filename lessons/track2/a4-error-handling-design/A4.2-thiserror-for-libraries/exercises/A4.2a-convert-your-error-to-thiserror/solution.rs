use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum TransferError {
    #[error("need {needed}, have {available}")]
    InsufficientFunds { needed: u64, available: u64 },
    #[error("no account {0}")]
    AccountNotFound(String),
    #[error("cannot transfer to the same account")]
    SameAccount,
}

fn main() {
    println!("{}", TransferError::InsufficientFunds { needed: 50, available: 20 });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn messages() {
        assert_eq!(TransferError::AccountNotFound("x".into()).to_string(), "no account x");
        assert_eq!(TransferError::InsufficientFunds { needed: 2, available: 1 }.to_string(), "need 2, have 1");
    }
}