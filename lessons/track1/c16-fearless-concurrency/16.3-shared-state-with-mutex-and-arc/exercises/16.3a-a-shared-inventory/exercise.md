# A shared inventory

Store a HashMap<String, u32> of stock in Arc<Mutex<...>>. Write sell, then spawn four threads that each try to sell apples, and print the final stock.

Specification:
- fn sell(stock: &Mutex<HashMap<String, u32>>, item: &str) -> bool sells one of item: if its count is above zero, it subtracts 1 and returns true; otherwise it changes nothing and returns false.
- An item that isn't in the map can't be sold.
- Check and subtract while holding the lock, so two threads can never both sell the last one.
- In main, start with 5 apples and 2 pears, and spawn four threads that each try to sell 3 apples. Print how many were sold and the final stock.

Examples:
- With {"x": 1}, the first sell(&stock, "x") returns true and the second returns false.

Edge cases: twelve attempts on five apples sell exactly five, and the count stops at 0.

## Hints

- Inside, let mut s = stock.lock().unwrap(); then check and subtract.
- Use get_mut to change a value in place: match s.get_mut(item) { Some(n) if *n > 0 => ..., _ => false }.
- Give each thread its own Arc::clone(&stock); &stock then derefs to &Mutex.

## Explanation

Twelve attempts but only five apples, and the check-and-decrement happens while holding the lock, so two threads can never both sell the last apple. That race is exactly the kind of bug QA finds in systems without such guarantees.
