#[tokio::main]
async fn main() {
    let (router, _api) = axum_api::router_with_openapi();
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8081")
        .await
        .expect("failed to bind port 8081");
    println!("Axum server listening on http://localhost:8081");
    axum::serve(listener, router).await.expect("server error");
}
