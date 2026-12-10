const CM_PER_INCH: f64 = 2.54;
const METRES_PER_MILE: f64 = 1609.344;

fn main() {
    let inches = 12.0;
    let miles = 26.2;
    println!("{inches} in = {:.1} cm", inches * CM_PER_INCH);
    println!("{miles} mi = {:.1} m", miles * METRES_PER_MILE);
}