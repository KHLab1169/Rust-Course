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
            ApiError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal error".into()),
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

type Db = Arc<Mutex<Connection>>;

async fn create(State(db): State<Db>, Json(input): Json<NewTask>) -> Result<(StatusCode, Json<Task>), ApiError> {
    let title = validate_title(&input.title)?;
    let conn = db.lock().unwrap();
    conn.execute("INSERT INTO tasks (title) VALUES (?1)", [&title]).map_err(|e| ApiError::Internal(e.to_string()))?;
    let task = Task { id: conn.last_insert_rowid(), title, done: false };
    Ok((StatusCode::CREATED, Json(task)))
}

fn app(db: Db) -> Router {
    Router::new().route("/tasks", post(create)).with_state(db)
}

fn memory_db() -> Db {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("CREATE TABLE tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0);").unwrap();
    Arc::new(Mutex::new(c))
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