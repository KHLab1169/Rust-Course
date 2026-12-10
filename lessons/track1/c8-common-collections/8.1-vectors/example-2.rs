fn main() {
    let queue = vec!["Ada", "Ben", "Cy"];
    let position = 5;
    match queue.get(position) {
        Some(name) => println!("position {position}: {name}"),
        None => println!("position {position} is empty (only {} waiting)", queue.len()),
    }
    println!("now indexing directly...");
    let name = queue[position];
    println!("never reached: {name}");
}