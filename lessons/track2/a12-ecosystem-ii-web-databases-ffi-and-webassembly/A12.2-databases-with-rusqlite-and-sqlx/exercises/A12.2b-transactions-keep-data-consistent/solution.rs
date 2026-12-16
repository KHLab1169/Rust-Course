use rusqlite::{params, Connection};

fn setup() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE accounts (id INTEGER PRIMARY KEY, balance INTEGER NOT NULL);
                     INSERT INTO accounts VALUES (1, 100), (2, 0);").unwrap();
    c
}

fn transfer(conn: &mut Connection, from: i64, to: i64, amount: i64) -> Result<(), String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let bal: i64 = tx.query_row("SELECT balance FROM accounts WHERE id = ?1", [from], |r| r.get(0)).map_err(|e| e.to_string())?;
    if amount <= 0 {
        return Err(format!("amount must be positive, got {amount}"));
    }
    if bal < amount {
        return Err(format!("insufficient funds: {bal} < {amount}")); // tx dropped: rollback
    }
    tx.execute("UPDATE accounts SET balance = balance - ?1 WHERE id = ?2", params![amount, from]).map_err(|e| e.to_string())?;
    let credited = tx.execute("UPDATE accounts SET balance = balance + ?1 WHERE id = ?2", params![amount, to]).map_err(|e| e.to_string())?;
    if credited == 0 {
        return Err(format!("no account {to}")); // rollback: the debit above is undone
    }
    tx.commit().map_err(|e| e.to_string())
}

fn balance(c: &Connection, id: i64) -> i64 {
    c.query_row("SELECT balance FROM accounts WHERE id = ?1", [id], |r| r.get(0)).unwrap()
}

fn main() {
    let mut c = setup();
    println!("{:?}", transfer(&mut c, 1, 2, 30));
    println!("{} {}", balance(&c, 1), balance(&c, 2));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_transfer_changes_nothing() {
        let mut c = setup();
        assert!(transfer(&mut c, 1, 2, 500).is_err());
        assert_eq!((balance(&c, 1), balance(&c, 2)), (100, 0));
        transfer(&mut c, 1, 2, 40).unwrap();
        assert_eq!((balance(&c, 1), balance(&c, 2)), (60, 40));
    }

    #[test]
    fn a_missing_receiver_undoes_the_debit() {
        let mut c = setup();
        assert!(transfer(&mut c, 1, 99, 30).is_err());
        assert_eq!(balance(&c, 1), 100);
    }

    #[test]
    fn a_negative_amount_is_refused() {
        let mut c = setup();
        assert!(transfer(&mut c, 1, 2, -50).is_err());
        assert_eq!((balance(&c, 1), balance(&c, 2)), (100, 0));
    }
}