use actix_web::{get, test, web, App, HttpResponse, Responder};

#[get("/tasks/{id}")]
async fn get_task(repo: web::Data<Repo>, id: web::Path<u32>) -> impl Responder {
    match repo.get(*id) {
        Some(task) => HttpResponse::Ok().json(task),
        None => HttpResponse::NotFound().finish(),
    }
}

#[actix_web::test]
async fn missing_task_is_404() {
    let app = test::init_service(App::new().app_data(web::Data::new(Repo::default())).service(get_task)).await;
    let req = test::TestRequest::get().uri("/tasks/99").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 404);
}