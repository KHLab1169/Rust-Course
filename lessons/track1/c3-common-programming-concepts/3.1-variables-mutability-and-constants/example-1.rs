const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    let mut total = SECONDS_PER_HOUR; // one hour
    total += 2 * SECONDS_PER_HOUR;     // two more
    total += 3 * SECONDS_PER_HOUR;     // and three more
    println!("total seconds: {total}");

    let input = "  42  ";
    let input = input.trim();                   // shadow: same name, trimmed &str
    let input: i32 = input.parse().unwrap();    // shadow again: now an i32
    println!("input doubled: {}", input * 2);

    let x = 5;
    {
        let x = x * 10;
        println!("inner x: {x}");
    }
    println!("outer x: {x}");
}