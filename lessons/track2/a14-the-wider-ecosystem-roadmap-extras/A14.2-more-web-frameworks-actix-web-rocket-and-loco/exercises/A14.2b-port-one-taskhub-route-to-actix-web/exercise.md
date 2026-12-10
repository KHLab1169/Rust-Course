# Port one taskhub route to actix-web

Take the GET /tasks/{id} route from your taskhub project and rewrite it with actix-web: a path extractor for the id, shared state with web::Data holding your repository, a 404 when the task doesn't exist, and an integration test using actix_web::test.

## Hints

- Shared state: App::new().app_data(web::Data::new(repo.clone())).
- Return HttpResponse::NotFound().finish() or HttpResponse::Ok().json(task).
- actix_web::test::init_service and test::call_service let you test without opening a port.

## Explanation

Porting one route is the fastest way to compare frameworks honestly: the same logic, the same test, two styles. In an interview, being able to say why you chose axum (Tokio-native, tower middleware) over actix-web (mature, fast, its own ecosystem) shows judgement, not just familiarity.

## Checklist

- The route returns JSON for an existing task and 404 otherwise
- State is shared with web::Data
- An actix_web::test test covers the 404 case
- You can explain one reason to choose each framework
