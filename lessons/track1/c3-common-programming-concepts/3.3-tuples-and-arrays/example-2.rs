fn main() {
    let months = ["Jan", "Feb", "Mar"];
    let index = "7".parse::<usize>().unwrap();    // pretend this came from the user
    println!("asking for month #{index}");
    let month = months[index];
    println!("never printed: {month}");
}