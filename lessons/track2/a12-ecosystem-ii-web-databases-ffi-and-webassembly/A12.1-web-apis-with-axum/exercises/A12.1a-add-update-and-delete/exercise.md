# Add update and delete

Extend the notes API with PUT /notes/{id} (replace the text, 404 if missing) and DELETE /notes/{id} (204 on success, 404 if missing), with tests for both.

## Hints

- .route("/notes/{id}", get(get_one).put(update).delete(remove))
- Return StatusCode::NO_CONTENT for a successful delete.
- Use iter_mut().find(...) to update in place, and position + remove to delete.

## Explanation

The ? inside update returns the 404 straight from the handler, because Result<Json<Note>, StatusCode> implements IntoResponse. Testing status codes for both the happy and missing paths is the core of API test coverage.

## Checklist

- Extend the notes API with PUT /notes/{id} (replace the text, 404 if missing) and DELETE /notes/{id} (204 on success, 404 if missing), with tests for both
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
