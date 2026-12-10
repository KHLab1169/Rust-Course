use std::time::Duration;

async fn mirror(name: &'static str, ms: u64) -> &'static str {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    println!("{name} finished its request"); // only the winner gets here
    name
}

#[tokio::main]
async fn main() {
    let winner = tokio::select! {
        n = mirror("eu-mirror", 80) => n,
        n = mirror("us-mirror", 30) => n,
    };
    println!("using {winner}");
    tokio::time::sleep(Duration::from_millis(100)).await; // the loser never prints
}