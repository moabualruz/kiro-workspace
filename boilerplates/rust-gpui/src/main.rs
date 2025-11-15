// Main entry point - GPUI UI will be implemented in task 5.2
// This is a placeholder that demonstrates the architecture

use rust_gpui_app::{CreateTask, ListTasks, SqliteTaskRepository};
use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    println!("Rust GPUI Task Manager");
    println!("======================");
    println!();
    println!("This is a boilerplate demonstrating hexagonal architecture");
    println!("with offline-first capabilities using SQLite storage.");
    println!();
    println!("GPUI UI components will be added in the next phase.");
    println!();

    // Initialize repository
    let repository = Arc::new(SqliteTaskRepository::new("tasks.db")?);

    // Create some example tasks
    let create_task = CreateTask::new(repository.clone());
    let list_tasks = ListTasks::new(repository.clone());

    println!("Creating example tasks...");
    create_task.execute(
        "Learn Rust".to_string(),
        Some("Study the Rust programming language".to_string()),
    )?;
    create_task.execute(
        "Build GPUI app".to_string(),
        Some("Create a desktop application with GPUI".to_string()),
    )?;
    create_task.execute("Write tests".to_string(), None)?;

    println!();
    println!("Current tasks:");
    println!("--------------");

    let tasks = list_tasks.execute()?;
    for task in tasks {
        let status = if task.is_completed() { "✓" } else { " " };
        println!(
            "[{}] {} - {}",
            status,
            task.title(),
            task.description().unwrap_or("No description")
        );
    }

    println!();
    println!("Architecture layers:");
    println!("  - Domain: Task entity and TaskRepository interface");
    println!("  - Application: Use cases (CreateTask, ListTasks, etc.)");
    println!("  - Infrastructure: SqliteTaskRepository implementation");
    println!("  - Presentation: GPUI views (to be implemented)");

    Ok(())
}
