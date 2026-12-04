use crate::database::{self, get_db, todo_status::TodoStatus};
use sqlx::{Row, query, sqlite::SqliteRow};
use std::str::FromStr;

// todo struct
#[derive(Debug, Clone)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub status: TodoStatus,
}

// todo operations trait
pub trait TodoOperations {
    // create todo
    async fn create(title: &str, description: &str) -> Result<(), sqlx::Error>;
    // fetch all todos
    async fn find_all() -> Result<Vec<Todo>, sqlx::Error>;
    // fetch todo by id
    async fn find_by_id(id: i64) -> Result<Option<Todo>, sqlx::Error>;
    // delete todo by id
    async fn delete_by_id(id: i64) -> Result<bool, sqlx::Error>;
    // update status to complete by id
    async fn update_status_by_id(id: i64, status: TodoStatus) -> Result<bool, sqlx::Error>;
}

impl TodoOperations for Todo {
    // create todo
    async fn create(title: &str, description: &str) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO todo (title, description, status) VALUES (?, ?, ?)")
            .bind(title)
            .bind(description)
            .bind(TodoStatus::Pending.to_string())
            .execute(get_db())
            .await?;
        Ok(())
    }

    // fetch all todos
    async fn find_all() -> Result<Vec<Todo>, sqlx::Error> {
        let fetched_todos: Vec<SqliteRow> = query("SELECT * FROM todo").fetch_all(get_db()).await?;
        let todos: Vec<Todo> = fetched_todos
            .into_iter()
            .map(|row| Todo {
                id: row.get("id"),
                title: row.get("title"),
                description: row.get("description"),
                status: TodoStatus::from_str(row.get("status")).unwrap(),
            })
            .collect();
        Ok(todos)
    }

    // fetch todo by id
    async fn find_by_id(id: i64) -> Result<Option<Todo>, sqlx::Error> {
        let fetched_todo = query("SELECT * FROM todo WHERE id = ?")
            .bind(id)
            .fetch_optional(get_db())
            .await?;
        let todo = fetched_todo.map(|row| Todo {
            id,
            title: row.get("title"),
            description: row.get("description"),
            status: TodoStatus::from_str(row.get("status")).unwrap(),
        });
        Ok(todo)
    }

    // delete todo by id
    async fn delete_by_id(id: i64) -> Result<bool, sqlx::Error> {
        let result = query("DELETE FROM todo WHERE id = ?")
            .bind(id)
            .execute(database::get_db())
            .await?;
        Ok(result.rows_affected() > 0)
    }

    // update status to complete by id
    async fn update_status_by_id(id: i64, status: TodoStatus) -> Result<bool, sqlx::Error> {
        let result = query("UPDATE todo SET status = ? WHERE id = ?")
            .bind(status.to_string())
            .bind(id)
            .execute(get_db())
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
