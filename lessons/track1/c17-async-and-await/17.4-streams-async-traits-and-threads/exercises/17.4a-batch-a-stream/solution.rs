use tokio_stream::StreamExt;

#[tokio::main]
async fn main() {
    let mut s = tokio_stream::iter(1..=20).filter(|n| n % 3 == 0);
    let mut batch = Vec::new();
    while let Some(n) = s.next().await {
        batch.push(n);
        if batch.len() == 2 {
            println!("batch {batch:?}");
            batch.clear();
        }
    }
    if !batch.is_empty() {
        println!("last batch {batch:?}");
    }
}