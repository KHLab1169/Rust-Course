fn distance(&(x1, y1): &(f64, f64), &(x2, y2): &(f64, f64)) -> f64 {
    todo!()
}

fn route_length(points: &[(f64, f64)]) -> f64 {
    todo!()
}
fn main() {
    let route = [(0.0, 0.0), (3.0, 4.0), (6.0, 8.0)];
    println!("route length {}", route_length(&route));
}
