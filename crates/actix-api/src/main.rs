use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Actix Web server listening on http://localhost:8082");
    HttpServer::new(|| App::new().configure(actix_api::configure_routes))
        .bind(("0.0.0.0", 8082))?
        .run()
        .await
}
