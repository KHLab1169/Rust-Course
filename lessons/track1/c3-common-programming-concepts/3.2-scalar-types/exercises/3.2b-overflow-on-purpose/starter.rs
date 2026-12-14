// Written for you: the first line names the function, its inputs with their types,
// and the type it gives back after ->. Lesson 3.4 shows how to write these yourself.
// Replace todo!() with your code; a last line without a semicolon is the value given back.
fn saturating(a: u8, b: u8) -> u8 {
    todo!()
}

fn wrapping(a: u8, b: u8) -> u8 {
    todo!()
}

fn main() {
    println!("saturating: {}", saturating(200, 100));
    println!("wrapping: {}", wrapping(200, 100));
    println!("when it fits: {}", saturating(200, 50));
}
