use axum::{extract::Query, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct Book {
    id: u32,
    title: String,
}

#[derive(Debug, Serialize)]
struct NewBook<'a> {
    title: &'a str,
}

async fn start_server() -> String {
    let app = Router::new()
        .route("/books", get(|Query(q): Query<HashMap<String, String>>| async move {
            let all = vec![Book { id: 1, title: "Dune".into() }, Book { id: 2, title: "Emma".into() }];
            let needle = q.get("q").cloned().unwrap_or_default().to_lowercase();
            Json(all.into_iter().filter(|b| b.title.to_lowercase().contains(&needle)).collect::<Vec<_>>())
        }))
        .route("/books", post(|Json(b): Json<serde_json::Value>| async move {
            (axum::http::StatusCode::CREATED, Json(Book { id: 3, title: b["title"].as_str().unwrap_or("").into() }))
        }))
        .route("/slow", get(|| async { tokio::time::sleep(Duration::from_secs(2)).await; "late" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    base
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let base = start_server().await;
    let client = reqwest::Client::builder().timeout(Duration::from_millis(300)).build()?;

    let found: Vec<Book> = client.get(format!("{base}/books")).query(&[("q", "dun")]).send().await?.json().await?;
    println!("search 'dun': {found:?}");

    let resp = client.post(format!("{base}/books")).json(&NewBook { title: "Kindred" }).send().await?;
    println!("POST status {} -> {:?}", resp.status(), resp.json::<Book>().await?);

    let missing = client.get(format!("{base}/authors")).send().await?;
    println!("404 is still Ok(response): status {}", missing.status());
    let err = missing.error_for_status().unwrap_err();
    println!("after error_for_status: error with status {:?}", err.status());

    match client.get(format!("{base}/slow")).send().await {
        Ok(_) => println!("unexpected"),
        Err(e) => println!("slow endpoint: timeout = {}", e.is_timeout()),
    }
    Ok(())
}