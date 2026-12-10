use futures::future::join_all;
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn check(ms: u64, healthy: bool) -> Result<(), String> {
    sleep(Duration::from_millis(ms)).await;
    if healthy { Ok(()) } else { Err("returned 500".into()) }
}

#[tokio::main]
async fn main() {
    let services = [("auth", 40, true), ("db", 90, true), ("search", 400, true), ("mail", 60, false), ("cdn", 10, true)];
    let checks = services
        .iter()
        .map(|&(_, ms, ok)| timeout(Duration::from_millis(150), check(ms, ok)));
    let results = join_all(checks).await;
    for ((name, _, _), r) in services.iter().zip(results) {
        let status = match r {
            Ok(Ok(())) => "UP".to_string(),
            Ok(Err(e)) => format!("DOWN ({e})"),
            Err(_) => "TIMEOUT".to_string(),
        };
        println!("{name:<8}{status}");
    }
}