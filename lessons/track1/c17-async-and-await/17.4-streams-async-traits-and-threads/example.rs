use std::time::Duration;
use tokio_stream::{wrappers::IntervalStream, StreamExt};

#[tokio::main]
async fn main() {
    let ticks = IntervalStream::new(tokio::time::interval(Duration::from_millis(10)));
    let mut count = 0;
    let mut evens = ticks
        .map(move |_| { count += 1; count - 1 })  // number each tick
        .filter(|i| i % 2 == 0)
        .take(4);
    while let Some(i) = evens.next().await {
        println!("tick {i}");
    }

    let mut words = tokio_stream::iter(["async", "streams", "are", "iterators"]).map(str::len);
    let mut total = 0;
    while let Some(n) = words.next().await {
        total += n;
    }
    println!("total letters: {total}");
}