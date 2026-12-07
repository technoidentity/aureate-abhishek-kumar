
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};
use tokio::sync::RwLock;

// ---------- MODELS ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Todo {
    id: u64,
    title: String,
    completed: bool,
}

#[derive(Serialize)]
struct ApiInfo {
    name: String,
    version: String,
}

#[derive(Deserialize)]
struct CreateTodo {
    title: String,
}

#[derive(Deserialize)]
struct UpdateTodo {
    title: Option<String>,
    completed: Option<bool>,
}

#[derive(Deserialize)]
struct TodoFilter {
    completed: Option<bool>,
}

#[derive(Deserialize)]
struct Pagination {
    limit: Option<usize>,
    offset: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExternalTodo {
    user_id: u64,
    id: u64,
    title: String,
    completed: bool,
}

// ---------- SHARED STATE ----------

struct AppState {
    todos: RwLock<HashMap<u64, Todo>>,
    next_id: AtomicU64,
    client: reqwest::Client,
}

type SharedState = Arc<AppState>;

// ========== SIMPLE ==========

// Q1: Return "API is running"
async fn health() -> &'static str {
    "API is running"
}

// Q2: Return name "Todo API" and version "1.0"
async fn api_info() -> Json<ApiInfo> {
    let info = ApiInfo{
        name: "TodoAPI".to_string(),
        version: "1.0".to_string(),
    };
    Json(info)
}

// Q3: Return two hardcoded todos
async fn sample_todos() -> Json<Vec<Todo>> {
    let todos = vec![
        Todo{
            id: 1,
            title: "Learn Rust".to_string(),
            completed: false,
        },
        Todo{
            id: 2,
            title: "Learn Axum".to_string(),
            completed: true,
        },
    ];
        Json(todos)
}

// ========== EASY ==========

// Q4: Read and return all stored todos
async fn list_todos(
    State(state): State<SharedState>,
) -> Json<Vec<Todo>> {
    let todos = state.todos.read().await;
    let values = todos.values();
    let result : Vec<Todo> = todos.values().cloned().collect();

    drop(todos);

    Json(result)

}

// Q5: Find todo by id, or return 404

async fn get_todo(
    State(state): State<SharedState>,
    Path(id): Path<u64>,
) -> Result<Json<Todo>, StatusCode> {

    // Step 1: Acquire read lock
    let todos = state.todos.read().await;

    // Step 2: Search for the todo by ID
    match todos.get(&id) {
        Some(todo) => Ok(Json(todo.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}


use std::sync::atomic::Ordering;

// ========== EASY ==========

// Q6: Create a Todo
async fn create_todo(
    State(state): State<SharedState>,
    Json(input): Json<CreateTodo>,
) -> Result<(StatusCode, Json<Todo>), StatusCode> {

    // Check whether the title is empty or only whitespace
    if input.title.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Generate a unique ID and increment the atomic counter
    let id = state.next_id.fetch_add(1, Ordering::Relaxed);

    // Create a new Todo
    let todo = Todo {
        id,
        title: input.title.trim().to_string(),
        completed: false,
    };

    // Acquire write lock to modify the HashMap
    let mut todos = state.todos.write().await;

    // Insert the Todo using its ID as the key
    todos.insert(id, todo.clone());

    // Return HTTP 201 Created with the Todo as JSON
    Ok((StatusCode::CREATED, Json(todo)))
}

// ========== MEDIUM ==========

// Q7: Update an existing Todo
async fn update_todo(
    State(state): State<SharedState>,
    Path(id): Path<u64>,
    Json(input): Json<UpdateTodo>,
) -> Result<Json<Todo>, StatusCode> {

    // Reject an empty title if a title was provided
    if let Some(ref title) = input.title {
        if title.trim().is_empty() {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    // Acquire write lock because we will modify a Todo
    let mut todos = state.todos.write().await;

    // Find the Todo by ID with mutable access
    match todos.get_mut(&id) {
        Some(todo) => {
            // Update title only if supplied
            if let Some(title) = input.title {
                todo.title = title.trim().to_string();
            }

            // Update completed only if supplied
            if let Some(completed) = input.completed {
                todo.completed = completed;
            }

            // Return the updated Todo as JSON
            Ok(Json(todo.clone()))
        }

        // Return 404 when ID doesn't exist
        None => Err(StatusCode::NOT_FOUND),
    }
}

// Q8: Delete an existing Todo
async fn delete_todo(
    State(state): State<SharedState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, StatusCode> {

    // Acquire write lock to modify the HashMap
    let mut todos = state.todos.write().await;

    // Remove the Todo using its ID
    match todos.remove(&id) {
        // Successfully deleted: HTTP 204
        Some(_) => Ok(StatusCode::NO_CONTENT),

        // Todo doesn't exist: HTTP 404
        None => Err(StatusCode::NOT_FOUND),
    }
}

// Q9: Filter Todos by completed status
async fn filter_todos(
    State(state): State<SharedState>,
    Query(filter): Query<TodoFilter>,
) -> Json<Vec<Todo>> {

    // Acquire read lock
    let todos = state.todos.read().await;

    // Iterate through all values in the HashMap
    let result: Vec<Todo> = todos
        .values()
        .filter(|todo| {
            match filter.completed {
                // Include only matching completed values
                Some(completed) => todo.completed == completed,

                // No filter supplied, so include all
                None => true,
            }
        })
        .cloned() // Convert &Todo into owned Todo
        .collect(); // Collect into Vec<Todo>

    // Return filtered Todos as JSON
    Json(result)
}

// ========== HARD ==========

// Q10: Sort by ID and paginate
async fn paginate_todos(
    State(state): State<SharedState>,
    Query(page): Query<Pagination>,
) -> Result<Json<Vec<Todo>>, StatusCode> {

    // Use default values when query parameters are missing
    let limit = page.limit.unwrap_or(10);
    let offset = page.offset.unwrap_or(0);

    // Limit must be between 1 and 50
    if limit == 0 || limit > 50 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Acquire read lock
    let todos = state.todos.read().await;

    // Copy HashMap values into a vector
    let mut result: Vec<Todo> =
        todos.values().cloned().collect();

    // Release the lock after copying
    drop(todos);

    // Sort Todos by ascending ID
    result.sort_by_key(|todo| todo.id);

    // Skip 'offset' records and take 'limit' records
    let paginated: Vec<Todo> = result
        .into_iter()
        .skip(offset)
        .take(limit)
        .collect();

    // Return paginated Todos
    Ok(Json(paginated))
}

// Q11: Create multiple Todos
async fn create_bulk_todos(
    State(state): State<SharedState>,
    Json(inputs): Json<Vec<CreateTodo>>,
) -> Result<(StatusCode, Json<Vec<Todo>>), StatusCode> {

    // Reject empty input or any Todo with an empty title
    // Validate everything before inserting anything
    if inputs.is_empty()
        || inputs.iter().any(|item| item.title.trim().is_empty())
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Acquire write lock
    let mut todos = state.todos.write().await;

    // Vector to store created Todos for the response
    let mut created = Vec::new();

    // Process each input Todo
    for input in inputs {
        // Generate a unique ID
        let id = state.next_id.fetch_add(1, Ordering::Relaxed);

        // Create the Todo
        let todo = Todo {
            id,
            title: input.title.trim().to_string(),
            completed: false,
        };

        // Insert into the shared HashMap
        todos.insert(id, todo.clone());

        // Add to the response vector
        created.push(todo);
    }

    // Return HTTP 201 with all newly created Todos
    Ok((StatusCode::CREATED, Json(created)))
}

// Q12: Fetch a Todo from an external API
async fn external_todo(
    State(state): State<SharedState>,
    Path(id): Path<u64>,
) -> Result<Json<ExternalTodo>, StatusCode> {

    // Construct the URL using the requested ID
    let url = format!(
        "https://jsonplaceholder.typicode.com/todos/{}",
        id
    );

    // Send GET request using reqwest
    let response = state
        .client
        .get(&url)
        .send()
        .await
        // Convert network errors into HTTP 502
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    // Return 404 when the external Todo doesn't exist
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(StatusCode::NOT_FOUND);
    }

    // Return 502 for any other unsuccessful upstream status
    if !response.status().is_success() {
        return Err(StatusCode::BAD_GATEWAY);
    }

    // Deserialize JSON response into ExternalTodo struct
    let todo: ExternalTodo = response
        .json()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;

    // Return the fetched Todo as JSON
    Ok(Json(todo))
}

// ---------- MAIN ----------

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState {
        todos: RwLock::new(HashMap::new()),
        next_id: AtomicU64::new(1),
        client: reqwest::Client::new(),
    });

    let app = Router::new()
        .route("/health", get(health))
        .route("/info", get(api_info))
        .route("/sample-todos", get(sample_todos))
        .route(
            "/todos",
            get(list_todos).post(create_todo),
        )
        .route(
            "/todos/filter",
            get(filter_todos),
        )
        .route(
            "/todos/page",
            get(paginate_todos),
        )
        .route(
            "/todos/bulk",
            axum::routing::post(create_bulk_todos),
        )
        .route(
            "/todos/{id}",
            get(get_todo)
                .patch(update_todo)
                .delete(delete_todo),
        )
        .route(
            "/external-todos/{id}",
            get(external_todo),
        )
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:3000"
    )
    .await
    .unwrap();

    println!("Server running on port 3000");

    axum::serve(listener, app).await.unwrap();
}
