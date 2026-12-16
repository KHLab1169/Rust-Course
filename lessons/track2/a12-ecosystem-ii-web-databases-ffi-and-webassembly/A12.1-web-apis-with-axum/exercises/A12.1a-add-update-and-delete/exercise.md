# Add update and delete

Extend the notes API with PUT /notes/{id} (replace the text, 404 if missing) and DELETE /notes/{id} (204 on success, 404 if missing), with tests for both.

Write what the two routes do to the list of notes here first. Then, in your own project, call these functions from the axum handlers and turn their answers into status codes.

Specification:
- struct Note { id, text } is written for you.
- fn update(notes: &mut [Note], id: u32, text: String) -> Option<Note> replaces the text of the note with this id and returns a copy of the changed note, or None if there is no such note.
- fn remove(notes: &mut Vec<Note>, id: u32) -> bool removes the note with this id and returns true, or returns false if there is no such note.

Examples:
- Removing note 1 twice gives true, then false.

Edge cases: go by the id, not by the place in the list. The other notes stay as they are, in the same order.

## Hints

- Use iter_mut().find(...) to update in place, and position + remove to delete.
- In your project: .route("/notes/{id}", get(get_one).put(put_note).delete(delete_note))
- Return StatusCode::NO_CONTENT for a successful delete.

## Explanation

The functions know nothing about HTTP, so they are easy to test, and the handlers only choose a status code. In the PUT handler, ok_or turns None into the 404, because Result<Json<Note>, StatusCode> implements IntoResponse. Testing status codes for both the happy and missing paths is the core of API test coverage.

## Checklist

- In your project, PUT /notes/{id} replaces the text (404 if missing) and DELETE /notes/{id} removes the note (204 on success, 404 if missing)
- Tests cover the 404 for both routes, and a GET after DELETE also gives 404
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
