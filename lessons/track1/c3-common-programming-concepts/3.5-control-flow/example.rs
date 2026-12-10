fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");

    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;   // loop can return a value
        }
    };
    println!("result = {result}");

    'outer: for i in 1..=3 {
        for j in 1..=3 {
            if i * j == 4 { break 'outer; } // leave both loops
            print!("{} ", i * j);
        }
    }
    println!();

    for i in (1..4).rev() { print!("{i}... "); }
    println!("liftoff!");
}