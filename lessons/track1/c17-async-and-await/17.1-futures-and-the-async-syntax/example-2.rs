use std::future::Future;

fn add_later(a: u32, b: u32) -> impl Future<Output = u32> {
    async move { a + b }                         // an async block is a future too
}

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    let total = runtime.block_on(async {
        let x = add_later(2, 3).await;
        let y = add_later(x, 10).await;
        y * 2
    });
    println!("block_on returned {total}");
}