// actix-web. Cargo.toml: actix-web = "4"
use actix_web::{get, web, App, HttpServer, Responder};

#[get("/health")]
async fn health() -> impl Responder {
    "ok"
}

#[get("/hello/{name}")]
async fn hello(name: web::Path<String>) -> impl Responder {
    format!("Hello, {name}!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(health).service(hello))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}

// Rocket. Cargo.toml: rocket = "0.5"
//
// #[macro_use] extern crate rocket;
//
// #[get("/health")]
// fn health() -> &'static str { "ok" }
//
// #[get("/hello/<name>")]
// fn hello(name: &str) -> String { format!("Hello, {name}!") }
//
// #[launch]
// fn rocket() -> _ { rocket::build().mount("/", routes![health, hello]) }