#[derive(Debug, Clone)]
struct Accounts {
    balances: Vec<i64>,
}

struct Transaction<'a> {
    live: &'a mut Accounts,
    draft: Accounts,
    committed: bool,
}

impl<'a> Transaction<'a> {
    fn begin(live: &'a mut Accounts) -> Self {
        let draft = live.clone();
        Transaction { live, draft, committed: false }
    }
    fn commit(mut self) {
        *self.live = self.draft.clone();
        self.committed = true;
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if !self.committed {
            println!("  (rolled back)");
        }
    }
}

fn transfer(accounts: &mut Accounts, from: usize, to: usize, cents: i64) -> Result<(), String> {
    let mut tx = Transaction::begin(accounts);
    tx.draft.balances[from] -= cents;
    if tx.draft.balances[from] < 0 {
        return Err(format!("account {from} would go negative")); // tx dropped here
    }
    tx.draft.balances[to] += cents;
    tx.commit();
    Ok(())
}

fn main() {
    let mut accounts = Accounts { balances: vec![1000, 50] };
    println!("{:?}", transfer(&mut accounts, 0, 1, 300));
    println!("balances: {:?}", accounts.balances);
    println!("{:?}", transfer(&mut accounts, 1, 0, 900));
    println!("balances: {:?}", accounts.balances);
}