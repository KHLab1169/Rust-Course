use rand::Rng;

fn main() {
    let mut rng = rand::rng();
    let a = rng.random_range(1..=6);
    let b = rng.random_range(1..=6);
    println!("You rolled {a} and {b}, total {}", a + b);
}