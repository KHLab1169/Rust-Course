use tracing::{debug, info, instrument, warn};

#[derive(Debug)]
struct Order {
    id: u32,
    items: Vec<(&'static str, u32)>,
}

#[instrument(skip(order, stock), fields(order_id = order.id))]
fn checkout(order: &Order, stock: &mut std::collections::HashMap<&'static str, u32>) -> Result<u32, String> {
    let mut total = 0;
    for (item, qty) in &order.items {
        let left = stock.get_mut(item).ok_or(format!("no such item {item}"))?;
        if *left < *qty {
            warn!(item, wanted = qty, available = *left, "not enough stock");
            return Err(format!("{item} out of stock"));
        }
        *left -= qty;
        debug!(item, qty, remaining = *left, "reserved");
        total += qty * 250;
    }
    info!(total_cents = total, "order placed");
    Ok(total)
}

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .without_time()
        .with_ansi(false)
        .with_target(false)
        .with_writer(std::io::stdout)
        .init();

    let mut stock = std::collections::HashMap::from([("tea", 5), ("cake", 1)]);
    let _ = checkout(&Order { id: 1, items: vec![("tea", 2), ("cake", 1)] }, &mut stock);
    let _ = checkout(&Order { id: 2, items: vec![("cake", 1)] }, &mut stock);
    let value = dbg!(stock["tea"] * 2);
    println!("dbg! returned {value}");
}