#[derive(Debug, PartialEq)]
pub enum ApiError {
    Validation(String),
}

impl ApiError {
    pub fn status(&self) -> u16 {
        match self {
            ApiError::Validation(_) => 422,
        }
    }
}

pub fn validate(text: &str) -> Result<(), ApiError> {
    if text.trim().is_empty() {
        return Err(ApiError::Validation("text must not be empty".into()));
    }
    if text.chars().count() >= 280 {
        return Err(ApiError::Validation("text must be at most 280 characters".into()));
    }
    Ok(())
}

/* The rest of your project, with axum, serde, serde_json and tokio:

use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::Deserialize;
use serde_json::json;

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        match self {
            ApiError::Validation(msg) => (status, Json(json!({ "error": msg }))).into_response(),
        }
    }
}

#[derive(Deserialize)]
struct NewNote { text: String }

async fn create(Json(input): Json<NewNote>) -> Result<(StatusCode, String), ApiError> {
    validate(&input.text)?;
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
    #[tokio::test]
    async fn a_refused_note_gets_422_and_a_json_error() {
        let response = create(Json(NewNote { text: "  ".into() })).await.into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let body = axum::body::to_bytes(response.into_body(), 1024).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["error"], "text must not be empty");
    }
}
*/

fn main() {
    for text in ["buy milk", "  "] {
        match validate(text) {
            Ok(()) => println!("{text:?} is fine"),
            Err(e) => println!("{text:?} gets {}: {e:?}", e.status()),
        }
    }
}
