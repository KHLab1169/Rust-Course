use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]
struct Note { id: u32, text: String }

#[derive(Deserialize)]
struct NewNote { text: String }

type Db = Arc<Mutex<Vec<Note>>>;

async fn list(State(db): State<Db>) -> Json<Vec<Note>> {
    Json(db.lock().unwrap().clone())
}

async fn create(State(db): State<Db>, Json(input): Json<NewNote>) -> (StatusCode, Json<Note>) {
    let mut notes = db.lock().unwrap();
    let note = Note { id: notes.len() as u32 + 1, text: input.text };
    notes.push(note.clone());
    (StatusCode::CREATED, Json(note))
}

async fn get_one(State(db): State<Db>, Path(id): Path<u32>) -> Result<Json<Note>, StatusCode> {
    db.lock().unwrap().iter().find(|n| n.id == id).cloned().map(Json).ok_or(StatusCode::NOT_FOUND)
}

fn app(db: Db) -> Router {
    Router::new()
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", get(get_one))
        .with_state(db)
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app(Db::default())).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn create_then_get() {
        let db = Db::default();
        let res = app(db.clone())
            .oneshot(Request::post("/notes").header("content-type", "application/json").body(Body::from(r#"{"text":"learn axum"}"#)).unwrap())
            .await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let res = app(db).oneshot(Request::get("/notes/1").body(Body::empty()).unwrap()).await.unwrap();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(String::from_utf8_lossy(&body).contains("learn axum"));
    }
}