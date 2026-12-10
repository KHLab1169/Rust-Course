# Plan the API

Design the resources, routes, request and response shapes, status codes and error format before writing handlers, and choose a layered structure (routes, service, repository).

## Idea

**taskhub** is a REST API for tasks, built the way production services are. The first step is the **contract**: the resources (a task with id, title, done, due date, created time), the routes (`GET /tasks`, `POST /tasks`, `GET/PATCH/DELETE /tasks/{id}`, `GET /health`), the request and response shapes, the **status codes** (200 OK, 201 Created, 204 No Content, 404 Not Found, 422 for validation errors) and a single **error format** (`{"error": "..."}`) used everywhere. Writing this down first means the handlers, the tests and the README all agree, and a front-end developer could start before the server exists.

**Pagination** is part of the contract from day one: `GET /tasks?page=2&per_page=20` returns `items` plus `page`, `per_page` and `total`, with defaults for missing parameters and a cap on `per_page` so one request can't ask for a million rows. Filtering (`?status=open`) follows the same pattern.

Structure the code in **layers**: **routes** (HTTP only: extract, call, convert to responses), a **service** (business rules such as "a title can't be empty" or "a done task can't be un-done after 30 days") and a **repository** (SQL only). Each layer depends on the one below through plain functions or a trait, so the rules can be tested without HTTP and the SQL without the rules.

## How

- Write the contract: routes, shapes, status codes, one error format.
- Paginate with `page`/`per_page`, defaults and a maximum; return `total`.
- Validate query parameters into a typed struct with defaults.
- Layers: routes → service → repository, each testable alone.
- Keep HTTP types out of the service and SQL out of the routes.

## Common mistakes

**Designing the API while writing handlers.** Write the contract first; it keeps everything consistent.

**Unbounded list endpoints.** Paginate with a maximum page size from the start.

**Business rules inside handlers.** Put them in a service layer you can test without HTTP.

## Key points

- A written contract defines routes, shapes, status codes and errors.
- Paginate with defaults, caps and a total count.
- Routes, service and repository each have one job.
- Each layer is testable on its own.
