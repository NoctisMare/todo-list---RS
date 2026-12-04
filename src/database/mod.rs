use std::sync::OnceLock;

use sqlx::{Pool, Sqlite, sqlite};
use tokio::fs;

pub mod todo_status;
pub mod todo;

// database instace
static DB: OnceLock<Pool<Sqlite>> = OnceLock::new();

// get database instance
pub fn get_db() -> &'static Pool<Sqlite> {
    DB.get().expect("[!] Database not initialized!")
}

// connect to database
pub async fn connect_db() -> Result<(), sqlx::Error> {
    // database directory
    fs::create_dir_all("./data")
        .await
        .expect("[!] Failed to create database directory!");

    // create database instance
    let db: Pool<Sqlite> = sqlite::SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite:./data/todo.db?mode=rwc")
        .await?;
    println!("*** Database connected ***");
    DB.set(db).expect("[!] Database already initialized.");

    // todo database table
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS todo (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending'
                CHECK (status IN ('pending', 'completed'))
        )",
    )
    .execute(get_db())
    .await?;
    println!("[+] Todo table initialized.");
    Ok(())
}
