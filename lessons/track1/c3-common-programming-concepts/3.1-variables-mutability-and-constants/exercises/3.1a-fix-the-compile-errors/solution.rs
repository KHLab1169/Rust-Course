fn main() {
    // 1. With mut: the same variable changes
    let mut total = 0;
    total = total + 5;
    println!("{total}");

    // 2. With shadowing: a new variable with the same name
    let count = 0;
    let count = count + 5;
    println!("{count}");
}