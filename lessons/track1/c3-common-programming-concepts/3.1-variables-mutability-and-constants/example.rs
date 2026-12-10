const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    let x = 5;
    // x = 6;          // error: cannot assign twice to immutable variable
    let mut y = 5;
    y += 1;             // fine, y is mutable

    let x = x * 2;      // shadowing: a new x that hides the old one
    let spaces = "   ";
    let spaces = spaces.len(); // same name, new type (usize)

    println!("x = {x}, y = {y}, spaces = {spaces}, hour = {SECONDS_PER_HOUR}s");
}