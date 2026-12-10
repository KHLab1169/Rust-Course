use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;

#[derive(Debug)]
enum AppError {
    NotFound(String),
    Invalid(String),
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            AppError::Invalid(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
            AppError::Internal(m) => {
                eprintln!("internal error: {m}");           // log details, hide them from clients
                (StatusCode::INTERNAL_SERVER_ERROR, "something went wrong".to_string())
            }
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

fn main() {
    for e in [AppError::NotFound("note 9".into()), AppError::Invalid("text is empty".into()), AppError::Internal("db locked".into())] {
        let r = e.into_response();
        println!("{} {:?}", r.status(), r.headers()["content-type"]);
    }
}