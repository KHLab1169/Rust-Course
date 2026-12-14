fn summary(temps: [f64; 7]) -> (f64, f64, f64) {
    let mut high = 0.0; // nothing is colder than zero... is it?
    let mut low = f64::MAX;
    let mut sum = 0.0;
    for t in temps {
        if t > high {
            high = t;
        }
        if t < low {
            low = t;
        }
        sum += t;
    }
    (high, low, sum / temps.len() as f64)
}

fn main() {
    let (high, low, avg) = summary([21.5, 19.0, 23.1, 18.4, 25.0, 22.2, 20.7]);
    println!("high {high}, low {low}, average {avg:.1}");
}
