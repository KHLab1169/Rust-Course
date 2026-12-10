# Examples for A14.2

## Worked example: The same endpoint in actix-web and Rocket

All three ideas you learned with axum carry over: handlers are async functions, extractors pull typed data from the request, and the framework turns your return value into a response. The differences are style: actix-web uses attribute macros and its own App builder, Rocket leans on macros and conventions, and Loco adds generators, migrations and background jobs on top of axum, much like Rails.

## Example 1: Extractors, without a framework

In axum this is `Path(id): Path<u32>, Query(q): Query<Params>`; in actix-web `web::Path<u32>` and `web::Query<Params>`; in Rocket a `<id>` segment and a query guard. Seeing the plain version makes every framework's extractor look familiar.
