use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{Request, StatusCode},
    routing::get,
    Json, Router,
};
use http_body_util::BodyExt;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

#[derive(Clone, Serialize)]
struct Note { id: u32, text: String }

#[derive(Deserialize)]
struct NewNote { text: String }

#[derive(Deserialize)]
struct Filter { contains: Option<String> }

#[derive(Clone, Default)]
struct AppState { notes: Arc<Mutex<Vec<Note>>> }

async fn list(State(s): State<AppState>, Query(f): Query<Filter>) -> Json<Vec<Note>> {
    let notes = s.notes.lock().unwrap();
    let needle = f.contains.unwrap_or_default();
    Json(notes.iter().filter(|n| n.text.contains(&needle)).cloned().collect())
}

async fn create(State(s): State<AppState>, Json(new): Json<NewNote>) -> Result<(StatusCode, Json<Note>), (StatusCode, String)> {
    if new.text.trim().is_empty() {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "text must not be empty".into()));
    }
    let mut notes = s.notes.lock().unwrap();
    let note = Note { id: notes.len() as u32 + 1, text: new.text };
    notes.push(note.clone());
    Ok((StatusCode::CREATED, Json(note)))
}

async fn show(State(s): State<AppState>, Path(id): Path<u32>) -> Result<Json<Note>, StatusCode> {
    s.notes.lock().unwrap().iter().find(|n| n.id == id).cloned().map(Json).ok_or(StatusCode::NOT_FOUND)
}

fn app() -> Router {
    Router::new()
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", get(show))
        .with_state(AppState::default())
}

async fn call(app: &Router, method: &str, uri: &str, body: &str) -> String {
    let req = Request::builder().method(method).uri(uri).header("content-type", "application/json").body(Body::from(body.to_string())).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    format!("{method:4} {uri:24} -> {} {}", status.as_u16(), String::from_utf8_lossy(&bytes))
}

#[tokio::main]
async fn main() {
    let app = app();
    println!("{}", call(&app, "POST", "/notes", r#"{"text":"buy tea"}"#).await);
    println!("{}", call(&app, "POST", "/notes", r#"{"text":"call Ada"}"#).await);
    println!("{}", call(&app, "POST", "/notes", r#"{"text":"  "}"#).await);
    println!("{}", call(&app, "POST", "/notes", r#"{"txt":"typo"}"#).await);
    println!("{}", call(&app, "GET", "/notes?contains=tea", "").await);
    println!("{}", call(&app, "GET", "/notes/2", "").await);
    println!("{}", call(&app, "GET", "/notes/99", "").await);
    println!("{}", call(&app, "GET", "/notes/abc", "").await);
}