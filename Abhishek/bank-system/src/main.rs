use axum::{
    extract::Path,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct Account {
    id: u32,
    balance: u32,
}

#[derive(Deserialize)]
struct Deposit {
    amount: u32,
}

async fn get_account(
    Path(id): Path<u32>,
) -> Json<Account>{
    Json(Account {
        id,
        balance: 5000,
    })
}

async fn deposit(
    Path(id): Path<u32>,
    Json(payload): Json<Deposit>,
) -> (StatusCode, Json<Account>) {
    let account = Account {
        id,
        balance: 5000 + payload.amount,
    };

    (StatusCode::OK, Json(account))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/accounts/{id}", get(get_account))
        .route("/accounts/{id}/deposits", post(deposit));
    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:3000"
    )
    .await
    .unwrap();
    axum::serve(listener, app).await.unwrap();
}