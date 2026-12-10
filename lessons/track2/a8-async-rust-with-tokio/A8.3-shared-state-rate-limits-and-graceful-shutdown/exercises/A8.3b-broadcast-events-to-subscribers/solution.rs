use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _) = broadcast::channel::<String>(16);
    let mut subs = Vec::new();
    for name in ["slack", "email", "dashboard"] {
        let mut rx = tx.subscribe();
        subs.push(tokio::spawn(async move {
            let mut got = Vec::new();
            while let Ok(ev) = rx.recv().await {
                got.push(ev);
            }
            println!("{name} received {got:?}");
        }));
    }
    for ev in ["deploy started", "deploy finished"] {
        tx.send(ev.to_string()).unwrap();
    }
    drop(tx); // closing the channel ends every subscriber's loop
    for s in subs {
        s.await.unwrap();
    }
}