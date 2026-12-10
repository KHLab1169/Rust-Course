# Web APIs with axum

Routes and handlers, extractors for paths, queries and JSON bodies, shared state with State, returning status codes and JSON, and testing handlers without a network.

## Idea

**axum** is a web framework built on Tokio, hyper and tower. An application is a **`Router`** that maps paths and methods to **handlers**: `Router::new().route("/notes", get(list).post(create)).route("/notes/{id}", get(show))`. A handler is just an async function whose **arguments are extractors** and whose **return value implements `IntoResponse`**.

**Extractors** pull typed data from the request: `Path(id): Path<u32>` (from `/notes/{id}`), `Query(params): Query<Filter>` (the query string into a serde struct), `Json(body): Json<NewNote>` (the body, rejected with a 4xx if invalid), `State(state): State<AppState>` (shared application state), and `HeaderMap`. Failing extractors respond with an error automatically, so handlers only see valid input.

**Responses**: return `Json(value)`, a `String`, a `StatusCode`, a tuple like `(StatusCode::CREATED, Json(note))`, or `Result<T, AppError>` where your error type implements `IntoResponse`. **Shared state** is typically an `Arc` around a struct with a `Mutex` or a database pool, attached with `.with_state(state)`. Because a Router is a tower `Service`, you can **test handlers without a network** by calling `app.oneshot(request).await`.

## How

- `Router::new().route("/path/{id}", get(h).post(h2)).with_state(state)`.
- Extractors: `Path`, `Query`, `Json`, `State`, `HeaderMap`; the body extractor goes last.
- Return `Json`, `StatusCode`, tuples or `Result<_, E: IntoResponse>`.
- State: `#[derive(Clone)] struct AppState { notes: Arc<Mutex<..>> }`.
- Tests: `app.oneshot(Request::builder().uri("/").body(Body::empty())?).await`.

## Common mistakes

**Putting the `Json` body extractor before others.** The body-consuming extractor must be the last argument.

**Holding a std Mutex guard across `.await` in a handler.** Lock, copy, unlock; or use an async-aware store.

**Testing only by running the server and curling.** Use `oneshot` for fast, deterministic tests.

## Key points

- Routers map paths and methods to async handlers.
- Extractors turn requests into typed, validated arguments.
- Anything implementing `IntoResponse` can be returned, including your error type.
- `oneshot` tests the whole stack without a network.
