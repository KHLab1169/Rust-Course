use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::Deserialize;
use serde_json::json;

enum ApiError {
    Validation(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::Validation(msg) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": msg }))).into_response(),
        }
    }
}

#[derive(Deserialize)]
struct NewNote { text: String }

fn validate(n: &NewNote) -> Result<(), ApiError> {
    if n.text.trim().is_empty() {
        return Err(ApiError::Validation("text must not be empty".into()));
    }
    if n.text.chars().count() > 280 {
        return Err(ApiError::Validation("text must be at most 280 characters".into()));
    }
    Ok(())
}

async fn create(Json(input): Json<NewNote>) -> Result<(StatusCode, String), ApiError> {
    validate(&input)?;
    Ok((StatusCode::CREATED, input.text))
}

#[tokio::main]
async fn main() {
    let app = axum::Router::new().route("/notes", axum::routing::post(create));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rules() {
        assert!(validate(&NewNote { text: "  ".into() }).is_err());
        assert!(validate(&NewNote { text: "x".repeat(281) }).is_err());
        assert!(validate(&NewNote { text: "ok".into() }).is_ok());
    }
    #[test]
    fn status_code() {
        let r = ApiError::Validation("bad".into()).into_response();
        assert_eq!(r.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}