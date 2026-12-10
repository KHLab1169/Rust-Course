# A shared inventory

Store a HashMap<String, u32> of stock in Arc<Mutex<...>>. Spawn four threads that each sell items, reducing the stock but never below zero, and print the final stock.

## Hints

- fn sell(stock: &Mutex<HashMap<String, u32>>, item: &str) -> bool
- Inside, let mut s = stock.lock().unwrap(); then check and decrement.
- Use get_mut to change a value in place.

## Explanation

Twelve attempts but only five apples, and the check-and-decrement happens while holding the lock, so two threads can never both sell the last apple. That race is exactly the kind of bug QA finds in systems without such guarantees.

## Checklist

- Store a HashMap<String, u32> of stock in Arc<Mutex<...>>
- Spawn four threads that each sell items, reducing the stock but never below zero, and print the final stock
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
