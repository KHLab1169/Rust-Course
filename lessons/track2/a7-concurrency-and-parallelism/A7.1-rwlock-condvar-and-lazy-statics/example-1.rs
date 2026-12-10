use std::collections::HashMap;
use std::sync::{Arc, Condvar, LazyLock, Mutex, OnceLock, RwLock};
use std::thread;

static PRIMES: LazyLock<Vec<u32>> = LazyLock::new(|| {
    println!("  (building the prime table once)");
    (2..60).filter(|n| (2..*n).all(|d| n % d != 0)).collect()
});

static CONFIG: OnceLock<String> = OnceLock::new();

fn main() {
    let rates = Arc::new(RwLock::new(HashMap::from([("USD", 0.71), ("EUR", 0.66)])));
    let readers: Vec<_> = (0..4).map(|i| {
        let rates = Arc::clone(&rates);
        thread::spawn(move || {
            let r = rates.read().unwrap();              // many readers at once
            r.get(if i % 2 == 0 { "USD" } else { "EUR" }).copied().unwrap()
        })
    }).collect();
    let mut seen: Vec<f64> = readers.into_iter().map(|h| h.join().unwrap()).collect();
    seen.sort_by(f64::total_cmp);
    rates.write().unwrap().insert("GBP", 0.57);         // one writer, exclusive
    println!("readers saw {seen:?}; now {} currencies", rates.read().unwrap().len());

    let ready = Arc::new((Mutex::new(false), Condvar::new()));
    let r2 = Arc::clone(&ready);
    let loader = thread::spawn(move || {
        let (lock, cvar) = &*r2;
        *lock.lock().unwrap() = true;                    // pretend we loaded something
        cvar.notify_all();
    });
    let (lock, cvar) = &*ready;
    let guard = cvar.wait_while(lock.lock().unwrap(), |done| !*done).unwrap();
    println!("main woke up, ready = {}", *guard);
    drop(guard);
    loader.join().unwrap();

    println!("first access: {} primes below 60", PRIMES.len());
    println!("second access: largest is {}", PRIMES.last().unwrap());
    let cfg = CONFIG.get_or_init(|| "loaded from env".to_string());
    let again = CONFIG.get_or_init(|| "never used".to_string());
    println!("config: {cfg} / {again}");
}