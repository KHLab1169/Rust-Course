#[derive(Debug)]
struct Order {
    item: &'static str,
    qty: u32,
    cents: u32,
    paid: bool,
}

fn main() {
    let orders = vec![
        Order { item: "tea", qty: 3, cents: 450, paid: true },
        Order { item: "cake", qty: 1, cents: 650, paid: false },
        Order { item: "scone", qty: 4, cents: 300, paid: true },
        Order { item: "tea", qty: 2, cents: 450, paid: true },
    ];

    let revenue: u32 = orders.iter().filter(|o| o.paid).map(|o| o.qty * o.cents).sum();
    println!("paid revenue: ${}.{:02}", revenue / 100, revenue % 100);

    let names: Vec<String> = orders.iter().enumerate().map(|(i, o)| format!("{}:{}", i + 1, o.item)).collect();
    println!("{names:?}");
    println!("biggest order: {:?}", orders.iter().max_by_key(|o| o.qty * o.cents).map(|o| o.item));
    println!("any unpaid? {} | all small? {}", orders.iter().any(|o| !o.paid), orders.iter().all(|o| o.qty < 10));

    let calls = std::cell::Cell::new(0);             // a counter the closure can bump through &
    let lazy = orders.iter().map(|o| { calls.set(calls.get() + 1); o.qty });
    println!("map created, closure calls so far: {}", calls.get());
    let first_two: Vec<u32> = lazy.take(2).collect();
    println!("took {first_two:?}, closure calls now: {}", calls.get());
}