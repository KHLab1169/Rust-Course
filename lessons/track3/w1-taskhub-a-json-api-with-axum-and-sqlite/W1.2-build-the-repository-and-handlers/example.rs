use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;

#[derive(Debug)]
pub enum ApiError {
    NotFound(u64),
    Validation(String),
    Internal(String),
}

impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self { ApiError::Internal(e.to_string()) }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            ApiError::NotFound(id) => (StatusCode::NOT_FOUND, format!("task {id} not found")),
            ApiError::Validation(m) => (StatusCode::UNPROCESSABLE_ENTITY, m),
            ApiError::Internal(m) => {
                eprintln!("internal error: {m}");            // log details, hide them from clients
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error".to_string())
            }
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn statuses() {
        assert_eq!(ApiError::NotFound(9).into_response().status(), StatusCode::NOT_FOUND);
        assert_eq!(ApiError::Validation("x".into()).into_response().status(), StatusCode::UNPROCESSABLE_ENTITY);
        let db_err: ApiError = rusqlite::Error::QueryReturnedNoRows.into();
        assert_eq!(db_err.into_response().status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}