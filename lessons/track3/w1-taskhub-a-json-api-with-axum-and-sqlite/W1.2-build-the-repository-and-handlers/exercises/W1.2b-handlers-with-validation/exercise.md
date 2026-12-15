# Handlers with validation

Write the create handler that validates a NewTask (title trimmed, 1 to 200 characters) and returns 201 with the task, using the ApiError type, plus an HTTP test with oneshot for the 201 and 422 cases. Share the repository as State<Arc<Mutex<TaskRepo>>>.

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
