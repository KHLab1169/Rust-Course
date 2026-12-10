use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    for (name, ms) in [("report", 60), ("thumbnail", 10), ("email", 35)] {
        set.spawn(async move {
            sleep(Duration::from_millis(ms)).await;
            if name == "email" {
                panic!("SMTP server unreachable");
            }
            name
        });
    }
    while let Some(result) = set.join_next().await {
        match result {
            Ok(name) => println!("finished: {name}"),
            Err(e) if e.is_panic() => println!("a task panicked"),
            Err(e) => println!("task error: {e}"),
        }
    }
}