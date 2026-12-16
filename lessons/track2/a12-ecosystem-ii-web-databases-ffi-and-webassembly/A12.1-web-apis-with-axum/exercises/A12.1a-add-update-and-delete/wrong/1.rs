/// In your project, also derive Serialize, so axum can send it as JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: u32,
    pub text: String,
}

pub fn update(notes: &mut [Note], id: u32, text: String) -> Option<Note> {
    let note = notes.iter_mut().find(|n| n.id == id)?;
    let before = note.clone();
    note.text = text;
    Some(before)
}

pub fn remove(notes: &mut Vec<Note>, id: u32) -> bool {
    match notes.iter().position(|n| n.id == id) {
        Some(i) => {
            notes.remove(i);
            true
        }
        None => false,
    }
}

/* The rest of your project, with axum, serde and tokio (Note also derives Serialize):

use axum::{extract::{Path, State}, http::StatusCode, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Deserialize)]
struct NewNote { text: String }
type Db = Arc<Mutex<Vec<Note>>>;

async fn get_one(State(db): State<Db>, Path(id): Path<u32>) -> Result<Json<Note>, StatusCode> {
    let notes = db.lock().unwrap();
    notes.iter().find(|n| n.id == id).cloned().map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn put_note(State(db): State<Db>, Path(id): Path<u32>, Json(input): Json<NewNote>) -> Result<Json<Note>, StatusCode> {
    update(&mut db.lock().unwrap(), id, input.text).map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn delete_note(State(db): State<Db>, Path(id): Path<u32>) -> StatusCode {
    if remove(&mut db.lock().unwrap(), id) { StatusCode::NO_CONTENT } else { StatusCode::NOT_FOUND }
}

fn app(db: Db) -> Router {
    Router::new().route("/notes/{id}", get(get_one).put(put_note).delete(delete_note)).with_state(db)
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

    async fn status(db: &Db, req: Request<Body>) -> StatusCode {
        app(db.clone()).oneshot(req).await.unwrap().status()
    }

    #[tokio::test]
    async fn put_updates_and_404s() {
        let db = seeded();
        let req = |id: u32| Request::put(format!("/notes/{id}")).header("content-type", "application/json").body(Body::from(r#"{"text":"b"}"#)).unwrap();
        assert_eq!(status(&db, req(1)).await, StatusCode::OK);
        assert_eq!(db.lock().unwrap()[0].text, "b");
        assert_eq!(status(&db, req(9)).await, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn delete_twice_then_get() {
        let db = seeded();
        let delete = || Request::delete("/notes/1").body(Body::empty()).unwrap();
        assert_eq!(status(&db, delete()).await, StatusCode::NO_CONTENT);
        assert_eq!(status(&db, delete()).await, StatusCode::NOT_FOUND);
        assert_eq!(status(&db, Request::get("/notes/1").body(Body::empty()).unwrap()).await, StatusCode::NOT_FOUND);
    }
}
*/

fn main() {
    let mut notes = vec![Note { id: 1, text: "first".into() }];
    println!("{:?}", update(&mut notes, 1, "changed".into()));
    println!("{} {}", remove(&mut notes, 1), remove(&mut notes, 1));
}
