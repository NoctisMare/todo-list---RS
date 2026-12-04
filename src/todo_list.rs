use crate::{
    database::{
        todo::{Todo, TodoOperations},
        todo_status::TodoStatus,
    },
    iostream::input::{get_i64, get_input},
};

// print all todos
pub async fn print_todos() -> Result<(), sqlx::Error> {
    println!("\n# All Todos.\n");
    println!("{:-<135}", "");
    println!(
        "| {:<10} | {:<30} | {:60.60} | {:<22} |",
        "ID", "TITLE", "DESCRIPTION", "STATUS"
    );
    println!("{:-<135}", "");
    let todos = Todo::find_all().await?;
    let mut completed: u64 = 0;
    let mut pending: u64 = 0;
    for todo in &todos {
        println!(
            "| {:<10} | {:<30} | {:60.60} | {:<22} |",
            todo.id,
            todo.title,
            todo.description,
            todo.status.to_string().to_uppercase()
        );
        match todo.status {
            TodoStatus::Pending => {
                pending += 1;
            }
            TodoStatus::Completed => {
                completed += 1;
            }
        }
    }
    println!("{:-<135}", "");
    println!("\n# Stats\n");
    println!("[*] Completed.....: {}", completed);
    println!("[*] Pending.......: {}", pending);
    println!("[*] Total rows....: {}", todos.len());
    Ok(())
}

// create todo
pub async fn create_todo() -> Result<(), sqlx::Error> {
    println!("\n# Add Todo.\n");
    let title = get_input("Enter Title...........")?.to_string();
    let description = get_input("Enter Description.....")?.to_string();
    Todo::create(&title, &description).await?;
    println!("\n[+] Added new todo successfully.");
    Ok(())
}

// delete todo
pub async fn delete_todo() -> Result<(), sqlx::Error> {
    println!("\n# Delete Todo\n");
    let id = get_i64("Enter id to delete")?;
    if !Todo::delete_by_id(id).await? {
        return Err(sqlx::Error::Protocol(format!(
            "Failed to delete todo with ID: {}",
            id
        )));
    }
    println!("\n[+] Todo of ID: {} deleted successfully.", id);
    Ok(())
}

// show todo details
pub async fn show_todo_detail() -> Result<(), sqlx::Error> {
    println!("\n# Show Details\n");
    let id = get_i64("Enter todo ID to view details")?;
    let todo = Todo::find_by_id(id).await?;
    if todo.is_none() {
        return Err(sqlx::Error::Protocol(format!(
            "Todo with ID {} not found.",
            id
        )));
    }
    let todo = todo.unwrap();
    println!("\n# Todo Contents\n");
    println!("| {:-<120} |", "");
    println!("| {:<120} |", format!("# Todo ID: {} ", id));
    println!("| {:-<120} |", "");
    println!("| {:.<20} | {:97} |", "Title", todo.title);
    println!("| {:-<120} |", "");
    println!("| {:.<20} | {:97.97} |", "Description", todo.description);
    println!("| {:-<120} |", "");
    println!(
        "| {:.<20} | {:97} |",
        "Status",
        todo.status.to_string().to_uppercase()
    );
    println!("| {:-<120} |", "");
    Ok(())
}

// update status to complete
pub async fn update_complete() -> Result<(), sqlx::Error> {
    println!("[*] Update Status Of Todo.\n");
    let id = get_i64("Enter todo ID")?;
    if !Todo::update_status_by_id(id, TodoStatus::Completed).await? {
        return Err(sqlx::Error::Protocol(format!(
            "Failed to update todo status of ID: {}",
            id
        )));
    }
    println!("\n[+] Todo status of ID: {} was updated.", id);
    Ok(())
}
