// Cargo.toml:  [dependencies]
//              rand = "0.9"
fn main() {
    let secret_number = rand::random_range(1..=100);
    println!("The secret number is: {secret_number}");
}