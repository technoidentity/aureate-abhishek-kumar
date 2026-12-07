// use axum::{routing::get, Router};

// async fn hello()-> &'static str{
//     "Hello from Axum!"
// }

// #[tokio::main]
// async fn main() {
//     let app = Router::new()
//         .route("/hello", get(hello));

//     let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
//         .await
//         .unwrap();

//     println!("Server running at http://127.0.0.1:3000");

//     axum::serve(listener, app).await.unwrap();
// }


// use axum::{
//     http::StatusCode,
//     routing::get,
//     JSON,
//     Router,
// }

// use serde::

use axum::{Json,http::StatusCode,routing::get, Router};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa::OpenApi;
use axum::extract::State;
use std::sync::{Arc, Mutex};
use utoipa_swagger_ui::SwaggerUi;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]

struct Quiz{
    id: u32,
    title: String,
}
#[derive(Deserialize, ToSchema)]
struct CreateQuiz{
    title: String,
}
type AppState = Arc<Mutex<Vec<Quiz>>>;
async fn home() -> &'static str{
    "Welcome to the Quiz API!"
}
//   GET
async fn get_quizzes(State(state): State<AppState>,) -> Json<Vec<Quiz>> {
    let quizzes = state.lock().unwrap();
    Json(quizzes.clone())

}

//Post /api/quizzes
#[utoipa::path(
    post,
    path = "/api/quizzes",
    request_body = CreateQuiz,
    responses(
        (status = 201, description = "Quiz created", body = Quiz)
    )
)]
async fn create_quiz(
    State(state): State<AppState>,
    Json(payload): Json<CreateQuiz>,
) -> (StatusCode, Json<Quiz>){
    let mut quizzes = state.lock().unwrap();
    let new_id = quizzes
        .iter()
        .map(|quiz|quiz.id)
        .max()
        .unwrap_or(0)+1;
    let quiz = Quiz {
        id: new_id,
        title: payload.title,
    };
    quizzes.push(quiz.clone());

    (StatusCode::CREATED, Json(quiz))
}
#[derive(OpenApi)]
#[openapi(
    paths(create_quiz),
    components(schemas(Quiz, CreateQuiz))
)]
struct ApiDoc;
#[tokio::main]
async fn main() {
    // let user =  User{
    //     id : 1,
    //     name: String::from("Abhishek"),
    // };

    // let json = serde_json::to_string(&user).unwrap();

    // println!("JSON: {}", json);
    // let new_user: User = serde_json::from_str(&json).unwrap();

    // println!("User: {:?}", new_user);
    let state: AppState = Arc::new(Mutex::new(vec![
    Quiz {
        id: 1,
        title: "Rust Basics".to_string(),
    },
    Quiz {
        id: 2,
        title: "HTTP Fundamentals".to_string(),
    },
    ]));
    let app = Router::new()
        .route("/", get(home))
        .route(
            "/api/quizzes",
            get(get_quizzes).post(create_quiz),
        )
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        )
        .with_state(state);
    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Server running at http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();


}

// async fn create_user(Json(user): Json<User>) -> Json<User> {
//     Json(user)
// }
