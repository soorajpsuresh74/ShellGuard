use actix_web::{App, HttpServer, HttpResponse, web};

pub async fn run_backend() -> std::io::Result<()> {
    println!("Starting REST API backend on http://127.0.0.1:8080");

    HttpServer::new(|| {
        App::new()
            .route("/health", web::get().to(|| async { HttpResponse::Ok().body("OK") }))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
