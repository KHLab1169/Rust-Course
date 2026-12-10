# Validation and error responses

Make create reject empty or longer-than-280-character text with 422 Unprocessable Entity and a JSON body {"error":"..."}, by introducing an ApiError enum that implements IntoResponse.

## Hints

- impl IntoResponse for ApiError { fn into_response(self) -> Response { (status, Json(json!({"error": msg}))).into_response() } }
- Handlers then return Result<(StatusCode, Json<Note>), ApiError>.
- Check the length with text.trim().is_empty() and text.chars().count() > 280.

## Explanation

One error type that knows how to become a response keeps every handler consistent, and ? converts lower-level errors once From impls are added. Counting chars rather than bytes keeps the limit fair for accented text.

## Checklist

- Make create reject empty or longer-than-280-character text with 422 Unprocessable Entity and a JSON body {"error":"..."}, by introducing an ApiError enum that implements IntoResponse
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
