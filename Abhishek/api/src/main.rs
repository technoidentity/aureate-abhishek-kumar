async fn hello() -> &'static str{
    "Hello Rust!"
}

#[tokio::main]
async main() {
    let app = Router::new()
        .route("/hello", get(hello));

    let listener = tokio::net::TcpListener::binf(
        "127.0.0.1:3000"
    ).await.unwrap();
    axum::serve(listener, app).await.unwrap();

}