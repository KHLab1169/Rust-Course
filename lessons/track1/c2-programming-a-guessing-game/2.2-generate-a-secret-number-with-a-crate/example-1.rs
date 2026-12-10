fn main() {
    let secret = rand::random_range(1..=100);
    println!("secret is between 1 and 100: {}", (1..=100).contains(&secret));

    let roll = rand::random_range(1..=6);
    println!("a die roll is between 1 and 6: {}", (1..=6).contains(&roll));

    let fraction: f64 = rand::random();
    println!("a random f64 is at least 0 and below 1: {}", (0.0..1.0).contains(&fraction));
}