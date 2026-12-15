fn distance(&(x1, y1): &(f64, f64), &(x2, y2): &(f64, f64)) -> f64 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}

fn route_length(points: &[(f64, f64)]) -> f64 {
    let mut total = 0.0;
    for w in points.windows(2) {
        total += distance(&points[0], &w[1]);
    }
    total
}

fn main() {
    let route = [(0.0, 0.0), (3.0, 4.0), (6.0, 8.0)];
    println!("route length {}", route_length(&route));
}
