const CM_PER_INCH: f64 = 2.54;
const METRES_PER_MILE: f64 = 1609.344;

fn inches_to_cm(inches: f64) -> f64 {
    inches / CM_PER_INCH // divides: centimetres are smaller, so there must be more of them
}

fn miles_to_metres(miles: f64) -> f64 {
    miles * METRES_PER_MILE
}

fn main() {
    println!("12 in = {:.1} cm", inches_to_cm(12.0));
    println!("26.2 mi = {:.1} m", miles_to_metres(26.2));
}
