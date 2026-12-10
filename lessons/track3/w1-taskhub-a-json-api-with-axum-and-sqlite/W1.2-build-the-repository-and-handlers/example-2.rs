use axum::{body::Body, extract::{Path, State}, http::{Request, StatusCode}, response::{IntoResponse, Response}, routing::{get, post}, Json, Router};
use http_body_util::BodyExt;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

#[derive(Serialize)]
struct Task { id: i64, title: String, done: bool }

#[derive(Deserialize)]
struct NewTask { title: String }

enum ApiError { NotFound(i64), Validation(String), Internal(String) }

impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self { ApiError::Internal(e.to_string()) }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            ApiError::NotFound(id) => (StatusCode::NOT_FOUND, format!("task {id} not found")),
            ApiError::Validation(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
            ApiError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal error".into()),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

type Db = Arc<Mutex<Connection>>;

async fn create(State(db): State<Db>, Json(new): Json<NewTask>) -> Result<(StatusCode, Json<Task>), ApiError> {
    let title = new.title.trim().to_string();
    if title.is_empty() {
        return Err(ApiError::Validation("title must not be empty".into()));
    }
    let conn = db.lock().unwrap();
    conn.execute("INSERT INTO tasks (title) VALUES (?1)", params![title])?;
    Ok((StatusCode::CREATED, Json(Task { id: conn.last_insert_rowid(), title, done: false })))
}

async fn show(State(db): State<Db>, Path(id): Path<i64>) -> Result<Json<Task>, ApiError> {
    let conn = db.lock().unwrap();
    conn.query_row("SELECT id, title, done FROM tasks WHERE id = ?1", params![id], |r| Ok(Task { id: r.get(0)?, title: r.get(1)?, done: r.get(2)? }))
        .optional()?
        .map(Json)
        .ok_or(ApiError::NotFound(id))
}

fn app() -> Router {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("CREATE TABLE tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0);").unwrap();
    Router::new()
        .route("/health", get(|| async { Json(json!({"status": "ok"})) }))
        .route("/tasks", post(create))
        .route("/tasks/{id}", get(show))
        .with_state(Arc::new(Mutex::new(conn)))
}

async fn send(app: &Router, method: &str, uri: &str, body: &str) -> (u16, String) {
    let req = Request::builder().method(method).uri(uri).header("content-type", "application/json").body(Body::from(body.to_string())).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status().as_u16();
    (status, String::from_utf8(resp.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
}

#[tokio::main]
async fn main() {
    let app = app();
    let checks = [
        ("GET", "/health", "", 200),
        ("POST", "/tasks", r#"{"title":"Write tests"}"#, 201),
        ("POST", "/tasks", r#"{"title":"   "}"#, 422),
        ("GET", "/tasks/1", "", 200),
        ("GET", "/tasks/9", "", 404),
    ];
    for (method, uri, body, expected) in checks {
        let (status, text) = send(&app, method, uri, body).await;
        let mark = if status == expected { "pass" } else { "FAIL" };
        println!("{mark} {method:4} {uri:9} {status} {text}");
    }
}