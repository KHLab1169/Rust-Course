fn total(prices: &[f64]) -> f64 {
    prices.iter().sum()
}

fn main() {
    let from_vec = vec![1.5, 2.5, 6.0];
    let from_array = [10.0, 20.0];
    println!("{} {} {}", total(&from_vec), total(&from_array), total(&from_vec[1..]));
    println!("empty: {}", total(&[]));
}