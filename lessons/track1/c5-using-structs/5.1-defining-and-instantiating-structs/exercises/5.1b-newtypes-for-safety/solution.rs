#[derive(Debug)]
struct Meters(f64);
#[derive(Debug)]
struct Feet(f64);

fn to_feet(m: Meters) -> Feet {
    Feet(m.0 * 3.28084)
}

fn main() {
    let height = Meters(1.8);
    println!("{:?}", to_feet(height));
    // to_feet(Feet(6.0)); // error[E0308]: expected `Meters`, found `Feet`
}
