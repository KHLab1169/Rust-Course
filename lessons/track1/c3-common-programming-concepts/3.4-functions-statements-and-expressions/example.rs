// Returns the area of a rectangle.
fn area(width: u32, height: u32) -> u32 {
    width * height          // no semicolon: this is the return value
}

fn main() {
    let y = {
        let x = 3;
        x + 1               // a block is an expression too
    };
    println!("y = {y}, area = {}", area(3, 4));
}