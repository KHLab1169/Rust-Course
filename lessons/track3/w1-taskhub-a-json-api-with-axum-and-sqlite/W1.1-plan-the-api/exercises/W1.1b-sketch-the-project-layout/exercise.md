# Sketch the project layout

Write the folder and module layout for taskhub, separating main.rs, the router, handlers, the domain model, the repository and errors, and mark which modules you will unit test and which you will test through HTTP.

## Hints

- Keep main.rs to configuration and server start-up.
- Put the Router construction in a function so tests can build it.
- The repository should be testable against an in-memory SQLite database.

## Explanation

Each layer is testable on its own, which keeps tests fast and failures easy to locate. The same layout scales to much larger services.

## Checklist

- Write the folder and module layout for taskhub, separating main.rs, the router, handlers, the domain model, the repository and errors, and mark which modules you will unit test and which you will test through HTTP
- You could explain each point out loud to someone else
