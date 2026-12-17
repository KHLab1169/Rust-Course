struct Meters(f64);
struct Feet(f64);

fn to_feet(m: Meters) -> Feet {
    todo!()
}

fn main() {
    let height = Meters(1.8);
    println!("{} feet", to_feet(height).0);
}
