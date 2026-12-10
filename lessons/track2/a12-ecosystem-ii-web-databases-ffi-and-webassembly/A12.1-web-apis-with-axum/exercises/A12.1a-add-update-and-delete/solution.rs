use axum::{extract::{Path, State}, http::StatusCode, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]
struct Note { id: u32, text: String }
#[derive(Deserialize)]
struct NewNote { text: String }
type Db = Arc<Mutex<Vec<Note>>>;

async fn update(State(db): State<Db>, Path(id): Path<u32>, Json(input): Json<NewNote>) -> Result<Json<Note>, StatusCode> {
    let mut notes = db.lock().unwrap();
    let note = notes.iter_mut().find(|n| n.id == id).ok_or(StatusCode::NOT_FOUND)?;
    note.text = input.text;
    Ok(Json(note.clone()))
}

async fn remove(State(db): State<Db>, Path(id): Path<u32>) -> StatusCode {
    let mut notes = db.lock().unwrap();
    match notes.iter().position(|n| n.id == id) {
        Some(i) => {
            notes.remove(i);
            StatusCode::NO_CONTENT
        }
        None => StatusCode::NOT_FOUND,
    }
}

fn app(db: Db) -> Router {
    Router::new().route("/notes/{id}", get(|| async { "use the full API" }).put(update).delete(remove)).with_state(db)
}

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(vec![Note { id: 1, text: "first".into() }]));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app(db)).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn seeded() -> Db {
        Arc::new(Mutex::new(vec![Note { id: 1, text: "a".into() }]))
    }

    #[tokio::test]
    async fn put_updates_and_404s() {
        let db = seeded();
        let req = |id: u32| Request::put(format!("/notes/{id}")).header("content-type", "application/json").body(Body::from(r#"{"text":"b"}"#)).unwrap();
        assert_eq!(app(db.clone()).oneshot(req(1)).await.unwrap().status(), StatusCode::OK);
        assert_eq!(db.lock().unwrap()[0].text, "b");
        assert_eq!(app(db).oneshot(req(9)).await.unwrap().status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn delete_twice() {
        let db = seeded();
        let req = || Request::delete("/notes/1").body(Body::empty()).unwrap();
        assert_eq!(app(db.clone()).oneshot(req()).await.unwrap().status(), StatusCode::NO_CONTENT);
        assert_eq!(app(db).oneshot(req()).await.unwrap().status(), StatusCode::NOT_FOUND);
    }
}