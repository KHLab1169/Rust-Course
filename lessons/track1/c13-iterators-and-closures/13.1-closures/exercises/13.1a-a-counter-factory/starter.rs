fn make_counter() -> impl FnMut() -> u32 {
    // Return a move closure that adds 1 to its own count and returns it.
    || todo!()
}

fn main() {
    let mut next = make_counter();
    println!("{} {} {}", next(), next(), next());
}
