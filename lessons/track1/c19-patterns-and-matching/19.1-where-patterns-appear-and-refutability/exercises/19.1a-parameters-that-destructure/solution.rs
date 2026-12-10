fn distance(&(x1, y1): &(f64, f64), &(x2, y2): &(f64, f64)) -> f64 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}

fn main() {
    let route = [(0.0, 0.0), (3.0, 4.0), (6.0, 8.0)];
    let mut total = 0.0;
    for w in route.windows(2) {
        total += distance(&w[0], &w[1]);
    }
    println!("route length {total}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_four_five() {
        assert_eq!(distance(&(0.0, 0.0), &(3.0, 4.0)), 5.0);
    }
}