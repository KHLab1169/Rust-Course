# More web frameworks: actix-web, Rocket and Loco

Recognise the main Rust web frameworks beyond axum: actix-web (mature and very fast, its own actor-based runtime on Tokio), Rocket (macro-driven and batteries-included) and Loco (a Rails-style framework built on axum), and pick one for a project.

## Idea

**axum** is the course's main web framework, but job descriptions and existing codebases often name others. **actix-web** is one of the oldest and fastest Rust frameworks; it uses attribute macros (`#[get("/path")]`), an `App` builder and its own extractors, and runs on Tokio through its own actix-rt runtime (version 4 no longer depends on the actix actor framework). **Rocket** is the most macro-driven: routes, guards and launch are declared with attributes, which makes small apps very short. **Loco** is a Rails-style framework built on axum: generators, migrations, background jobs and conventions out of the box.

The concepts transfer completely. Each framework maps a method and path to an async handler, uses **extractors** to turn parts of the request (path, query, JSON body, shared state) into typed arguments, and turns the return value into a response. Middleware, state sharing and testing utilities differ in name, not in idea.

Choose by context: axum when you want Tokio-native code and the tower middleware ecosystem, actix-web for a mature, high-performance option with a big user base, Rocket for quick, readable apps, Loco when a team wants Rails-style productivity.

## How

- actix-web: `#[get("/x")] async fn h() -> impl Responder`, `App::new().service(h)`, `web::Data` for state, `actix_web::test` for tests.
- Rocket: `#[get("/x")] fn h() -> &'static str`, `#[launch] fn rocket() -> _ { rocket::build().mount("/", routes![h]) }`.
- Loco: `cargo loco new`, generators for models and controllers, built on axum.
- Compare frameworks by porting one route with its test.

## Common mistakes

**Choosing by benchmark alone.** All of these are fast enough for most services; ecosystem and team fit matter more.

**Blocking inside a handler** (heavy CPU work or blocking I/O) in any async framework; use spawn_blocking.

**Testing only through a running server.** Each framework has an in-process test client.

## Key points

- actix-web, Rocket and Loco solve the same problems as axum in different styles.
- Handlers, extractors and responses are the shared concepts.
- Choose by ecosystem, team and project, then test in-process.
