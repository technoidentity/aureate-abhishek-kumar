use axum::{
    routing::get,
    Router,
    Json,
    debug_handler,
};


mod vehicle;


#[tokio::main]
async fn main() {
    let router1 = Router::new().route("/vehicle", get(vehicle::vehicle_get).post(vehicle::vehicle_post));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    axum::serve(listener, router1).await.unwrap();


}