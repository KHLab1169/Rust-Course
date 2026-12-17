#[derive(Debug)]
pub enum ApiError {
    /// The request was wrong: the message is for the client.
    Validation(String),
    /// Something broke on the server: the message is for the log only.
    Internal(String),
}

/// The status code and the message the client gets for an error.
pub fn status_and_message(error: &ApiError) -> (u16, String) {
    match error {
        ApiError::Validation(message) => (422, message.clone()),
        ApiError::Internal(_) => (500, "internal error".to_string()),
    }
}

/// A title is 1 to 200 characters long once the spaces around it are trimmed.
pub fn validate_title(raw: &str) -> Result<String, ApiError> {
    let title = raw.trim();
    match title.chars().count() {
        0 => Err(ApiError::Validation("title must not be empty".into())),
        n if n >= 200 => Err(ApiError::Validation("title must be at most 200 characters".into())),
        _ => Ok(title.to_string()),
    }
}

/* The rest of your project, with axum, rusqlite and serde (the handler, its error type and the HTTP test):

use axum::{extract::State, http::StatusCode, response::{IntoResponse, Response}, routing::post, Json, Router};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::{Arc, Mutex};

#[derive(Debug, Serialize, Clone)]
struct Task { id: i64, title: String, done: bool }

#[derive(Deserialize)]
struct NewTask { title: String }

enum ApiError { Validation(String), Internal(String) }

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (s, m) = match self {
            ApiError::Validation(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
            ApiError::Internal(m) => {
                eprintln!("internal error: {m}"); // the details are for the log, not the client
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error".into())
            }
        };
        (s, Json(json!({ "error": m }))).into_response()
    }
}

fn validate_title(raw: &str) -> Result<String, ApiError> {
    let t = raw.trim();
    match t.chars().count() {
        0 => Err(ApiError::Validation("title must not be empty".into())),
        n if n > 200 => Err(ApiError::Validation("title must be at most 200 characters".into())),
        _ => Ok(t.to_string()),
    }
}

// Only what this handler needs; W1.2a has the full repository.
struct TaskRepo { conn: Connection }

impl TaskRepo {
    fn in_memory() -> rusqlite::Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("CREATE TABLE tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0);")?;
        Ok(TaskRepo { conn })
    }
    fn create(&self, title: &str) -> rusqlite::Result<Task> {
        self.conn.execute("INSERT INTO tasks (title) VALUES (?1)", [title])?;
        Ok(Task { id: self.conn.last_insert_rowid(), title: title.into(), done: false })
    }
}

impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self { ApiError::Internal(e.to_string()) }
}

type Db = Arc<Mutex<TaskRepo>>;

async fn create(State(db): State<Db>, Json(input): Json<NewTask>) -> Result<(StatusCode, Json<Task>), ApiError> {
    let title = validate_title(&input.title)?;
    let task = db.lock().unwrap().create(&title)?; // the guard is dropped at the end of this line
    Ok((StatusCode::CREATED, Json(task)))
}

fn app(db: Db) -> Router {
    Router::new().route("/tasks", post(create)).with_state(db)
}

fn memory_db() -> Db {
    Arc::new(Mutex::new(TaskRepo::in_memory().unwrap()))
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app(memory_db())).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn post_json(body: &str) -> Request<Body> {
        Request::post("/tasks").header("content-type", "application/json").body(Body::from(body.to_string())).unwrap()
    }

    #[tokio::test]
    async fn creates_and_validates() {
        let db = memory_db();
        let ok = app(db.clone()).oneshot(post_json(r#"{"title":"  Write tests  "}"#)).await.unwrap();
        assert_eq!(ok.status(), StatusCode::CREATED);
        let bad = app(db).oneshot(post_json(r#"{"title":"   "}"#)).await.unwrap();
        assert_eq!(bad.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn title_rules() {
        assert!(validate_title(&"é".repeat(200)).is_ok());
        assert!(validate_title(&"é".repeat(201)).is_err());
    }
}
*/
