use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use dotenvy::dotenv;
use std::env;
use sqlx::FromRow;

#[derive(Debug, FromRow)]
struct Vehicle {
    id: i64,
    manufacturer : String,
    model : String,
    year: i32,

}

#[derive(Debug, FromRow)]
struct Programmer {
    id: i64,
    name: String,
    email : String,
    active: bool,
}


mod db;
// mod models;
mod repository;

async fn create_vehicle(
    pool: &PgPool,
    manufacturer: &str,
    model: &str,
    year: i32,
) -> Result<Vehicle, sqlx::Error> {
    let vehicle = sqlx::query_as::<_,Vehicle>(
        "INSERT INTO vehicles (manufacturer, model, year)
        VALUES ($1 , $2 , $3)
        RETURNING *"
    )
    .bind(manufacturer)
    .bind(model)
    .bind(year)
    .fetch_one(pool)
    .await?;

    Ok(vehicle)
}

async fn get_vehicle(
    pool: &PgPool,
    id: i64,
) -> Result<Vehicle, sqlx::Error>{
    let vehicle = sqlx::query_as::<_,Vehicle>(
        "SELECT * FROM vehicles WHERE id = $1"
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(vehicle)
}

async fn get_all_vehicles(
    pool: &PgPool
)-> Result<Vec<Vehicle>, sqlx::Error>{
    let vehicles = sqlx::query_as::<_, Vehicle>(
        "SELECT * FROM vehicles ORDER BY id ASC"
    )
    .fetch_all(pool)
    .await?;

    Ok(vehicles)
}

async fn update_vehicle(
    pool: &PgPool,
    id: i64,
    manufacturer: &str,
    model: &str,
    year: i32,
) -> Result<Option<Vehicle>, sqlx::Error>{
    let vehicle = sqlx::query_as::<_,Vehicle>(
        "UPDATE vehicles SET manufacturer = $1,
        model = $2,
        year = $3
        WHERE id = $4
        RETURNING *"
    )
    .bind(manufacturer)
    .bind(model)
    .bind(year)
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(vehicle)
}




#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("Database connected successfully");

    sqlx::query(
        "CREATE TABLE if NOT EXISTS vehicles(
            id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            manufacturer TEXT NOT NULL,
            model TEXT NOT NULL,
            year INTEGER NOT NULL
    )"
    ).execute(&pool)
     .await?;



    sqlx::query(
        "CREATE TABLE if not EXISTS programmers(
            id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT NOT NULL,
            active BOOLEAN NOT NULL
    )"
    ).execute(&pool)
    .await.unwrap();


    println!("Table created successfully");
    let vehicle = create_vehicle(
        &pool, "Porsche", "911 GT3", 2025
    ).await.unwrap();
    println!("{:#?}", vehicle);



    let name = "Rahul";
    let email = "rahul@example.com";
    let active = true;
    let result = sqlx::query(
        "INSERT INTO programmers (name, email, active)
        VALUES ($1, $2, $3)"
    )
    .bind(name)
    .bind(email)
    .bind(active)
    .execute(&pool)
    .await?;


    let vehicle = sqlx::query_as::<_,Vehicle>(
        "SELECT * FROM vehicles WHERE id = $1"
    )
    .bind(1_i64)
    .fetch_one(&pool)
    .await?;

    let result = sqlx::query(
        "UPDATE vehicles SET year = $1 WHERE id =$2"
    )
    .bind(2025_i32)
    .bind(19999_i64)
    .execute(&pool)
    .await?;

    println!("Rows updated: {}", result.rows_affected());

    let vehicle = sqlx::query_as::<_, Vehicle>(
    "UPDATE vehicles
     SET manufacturer = $1, model = $2, year = $3
     WHERE id = $4
     RETURNING *"
    )
    .bind("Mercedes")
    .bind("AMG GT")
    .bind(2025_i32)
    .bind(1_i64)
    .fetch_optional(&pool)
    .await?;

    match &vehicle {
        Some(v) => println!("{:#?}", v),
        None => println!("Vehicle not found"),
    }

    let programmer = sqlx::query_as::<_, Programmer>(
        "SELECT * FROM programmers"
    )
    .fetch_all(&pool)
    .await?;

    println!("{:#?}", programmer);

    println!("{:#?}", vehicle);



    println!("Affected rows: {}", result.rows_affected());
    println!("Table updated");


    println!("Vehicle inserted successfully!");

    Ok(())
}
