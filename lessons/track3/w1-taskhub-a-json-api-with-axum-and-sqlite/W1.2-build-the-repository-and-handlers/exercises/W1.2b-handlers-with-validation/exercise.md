# Handlers with validation

Write the create handler that validates a NewTask (title trimmed, 1 to 200 characters) and returns 201 with the task, using the ApiError type, plus an HTTP test with oneshot for the 201 and 422 cases. Share the repository as State<Arc<Mutex<TaskRepo>>>.

Write the two plain functions behind the handler here first: the validation, and what each error tells the client. Then, in your own project, write the handler and IntoResponse for ApiError with them, and the HTTP test.

Specification:
- enum ApiError, with Validation(String) and Internal(String), is written for you.
- pub fn validate_title(raw: &str) -> Result<String, ApiError> trims the title. If 1 to 200 characters are left, it returns them; otherwise it returns ApiError::Validation with a message for the client.
- pub fn status_and_message(error: &ApiError) -> (u16, String) gives 422 and the message for Validation, and 500 with "internal error" for Internal, whatever its details are.

Examples:
- validate_title("  Write tests  ") is Ok("Write tests").
- validate_title("   ") is Err(ApiError::Validation(..)).

Edge cases: titles of 1 and of 200 characters are accepted, and 201 are refused. Count characters, not bytes: 200 "é" are fine.

## Hints

- Validation lives in a plain function so it can be unit tested.
- Lock the mutex, call the repository, and let the guard drop before returning.
- In the test, build the app with an in-memory repository and send a POST with a JSON body.

## Explanation

Holding a std Mutex guard in this handler is fine because nothing awaits while it is held. Under heavy load you would move database work to spawn_blocking or use an async driver such as sqlx; the handler shape stays the same.

## Checklist

- Write the create handler that validates a NewTask (title trimmed, 1 to 200 characters) and returns 201 with the task, using the ApiError type, plus an HTTP test with oneshot for the 201 and 422 cases
- Titles of 1 and 200 characters are accepted, and blank or 201-character ones get 422
- Share the repository as State<Arc<Mutex<TaskRepo>>>
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
