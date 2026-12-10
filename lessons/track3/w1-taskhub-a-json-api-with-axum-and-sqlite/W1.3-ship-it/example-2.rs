use axum::{routing::get, Router};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/report", get(|| async {
        tokio::time::sleep(Duration::from_millis(300)).await;      // a slow request
        "report ready"
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/report", listener.local_addr().unwrap());
    let (stop_tx, stop_rx) = oneshot::channel::<()>();

    let server = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async { stop_rx.await.ok(); })   // real apps: tokio::signal::ctrl_c() or SIGTERM
            .await
            .unwrap();
    });

    let client = reqwest::Client::new();
    let started = Instant::now();
    let in_flight = tokio::spawn({
        let (client, url) = (client.clone(), url.clone());
        async move { client.get(url).send().await.unwrap().text().await.unwrap() }
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    stop_tx.send(()).unwrap();                                       // shutdown requested mid-request
    println!("in-flight request finished: {:?}", in_flight.await.unwrap());
    server.await.unwrap();
    println!("server exited after the request completed: {}", started.elapsed() >= Duration::from_millis(300));
    println!("new connections refused: {}", client.get(&url).send().await.is_err());
}