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
        match self {
            TransferError::InsufficientFunds { needed, available } => write!(f, "need {needed}, have {available}"),
            TransferError::AccountNotFound(id) => write!(f, "no account {id}"),
            TransferError::SameAccount => write!(f, "cannot transfer to the same account"),
        }
    }
}

impl std::error::Error for TransferError {}

fn transfer(accts: &mut HashMap<String, u64>, from: &str, to: &str, amount: u64) -> Result<(), TransferError> {
    if from == to {
        return Err(TransferError::SameAccount);
    }
    if !accts.contains_key(to) {
        return Err(TransferError::AccountNotFound(to.into()));
    }
    let bal = *accts.get(from).ok_or_else(|| TransferError::AccountNotFound(from.into()))?;
    if bal <= amount {
        return Err(TransferError::InsufficientFunds { needed: amount, available: bal });
    }
    *accts.get_mut(from).unwrap() -= amount;
    *accts.get_mut(to).unwrap() += amount;
    Ok(())
}

fn main() {
    let mut a = HashMap::from([("noor".to_string(), 20), ("sam".to_string(), 0)]);
    if let Err(e) = transfer(&mut a, "noor", "sam", 50) {
        println!("refused: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caller_can_read_amounts() {
        let mut a = HashMap::from([("a".to_string(), 5), ("b".to_string(), 0)]);
        match transfer(&mut a, "a", "b", 9) {
            Err(TransferError::InsufficientFunds { needed, available }) => assert_eq!((needed, available), (9, 5)),
            other => panic!("unexpected {other:?}"),
        }
    }
}
