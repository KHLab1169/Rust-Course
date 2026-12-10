fn main() {
    let temps = [21.5, 19.0, 23.1, 18.4, 25.0, 22.2, 20.7];
    let mut max = f64::MIN;
    let mut min = f64::MAX;
    let mut sum = 0.0;
    for t in temps {
        if t > max { max = t; }
        if t < min { min = t; }
        sum += t;
    }
    let avg = sum / temps.len() as f64;
    println!("high {max}, low {min}, average {avg:.1}");
}