# Validation and error responses

Make create reject empty or longer-than-280-character text with 422 Unprocessable Entity and a JSON body {"error":"..."}, by introducing an ApiError enum that implements IntoResponse.

Write the rules and the status code here first. Then, in your own project, implement IntoResponse for ApiError and use it in the create handler.

Specification:
- enum ApiError { Validation(String) } is written for you. The String is the message for the client, in your own words.
- fn validate(text: &str) -> Result<(), ApiError> refuses a text that is empty or only spaces, and a text of more than 280 characters, with a Validation error.
- The method status(&self) -> u16 of ApiError gives 422 for Validation.

Examples:
- validate("buy milk") is Ok(()).

Edge cases: exactly 280 characters is allowed. Count characters, not bytes, so accented letters count as one.

## Hints

- Check the length with text.trim().is_empty() and text.chars().count() > 280.
- In your project: impl IntoResponse for ApiError { fn into_response(self) -> Response { (status, Json(json!({"error": msg}))).into_response() } }
- Handlers then return Result<(StatusCode, Json<Note>), ApiError>.

## Explanation

One error type that knows how to become a response keeps every handler consistent, and ? converts lower-level errors once From impls are added. Counting chars rather than bytes keeps the limit fair for accented text.

## Checklist

- In your project, ApiError implements IntoResponse, and create uses it through ?
- A refused note gets a 422 status and a JSON body with an error field
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
