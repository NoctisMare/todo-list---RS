use tokio::process::Command;

use crate::iostream::input::get_input;
mod database;
mod iostream;
mod todo_list;

fn help() {
    println!(
        r#"
# Commands

help       : Show help
create     : Add a todo.
delete     : Delete a todo.
complete   : Set status of todo to 'COMPLETE'.
select     : Check details of selected todo.
show       : Show all todos.
exit       : Exit interface."#
    )
}

async fn clear() {
    Command::new("clear")
        .status()
        .await
        .expect("Failed to clear console.");
}
#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    database::connect_db().await?;
    loop {
        println!("");
        let choice = get_input("database>")?.to_owned();
        match choice.trim() {
            "clear" => clear().await,
            "create" => todo_list::create_todo().await?,
            "delete" => todo_list::delete_todo().await?,
            "complete" => todo_list::update_complete().await?,
            "select" => todo_list::show_todo_detail().await?,
            "show" => todo_list::print_todos().await?,
            "help" => help(),
            "exit" => {
                println!("[+] Exited.");
                break;
            }
            _ => {
                eprintln!("Invalid Command. Type 'help' to see help.")
            }
        }
    }
    Ok(())
}
