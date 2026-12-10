pub async fn price_with_tax(cents: u64) -> u64 {
    cents * 115 / 100 + 1
}

pub async fn basket_total(prices: Vec<u64>) -> u64 {
    let mut total = 0;
    for p in prices {
        total += price_with_tax(p).await;
    }
    total
}

pub async fn first_over(prices: Vec<u64>, limit: u64) -> Option<u64> {
    for p in prices {
        if price_with_tax(p).await > limit {
            return Some(p);
        }
    }
    None
}
