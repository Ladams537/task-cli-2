mod task_manager;

use std::env;
use task_manager::TaskManager;

const SAVE_FILE: &str = "tasks.json";

fn main() {
    // 1. Create and load the task manager
    let mut task_manager = TaskManager::new();
    task_manager.load_from_file(SAVE_FILE);

    // 2. Get command line arguments
    let args: Vec<String> = env::args().collect();
    let (command, args) = match args.get(1) {
        Some(cmd) => (cmd.as_str(), &args[2..]),
        None => {
            print_help();
            return;
        }
    };

    // 3. Parse the command
    match command {
        "list" => task_manager.list_tasks(),
        "add" => {
            let title = args.join(" ");
            if title.is_empty() {
                println!("Error: 'add' needs a title.");
            } else {
                task_manager.add_task(title);
            }
        }
        "done" => {
            if let Some(id_str) = args.get(0) {
                match id_str.parse::<u32>() {
                    Ok(id) => task_manager.mark_task_as_completed(id),
                    Err(_) => println!("Error: Invalid ID. Must be a number."),
                }
            } else {
                println!("Error: 'done' needs a task ID.");
            }
        }
        "remove" => {
            if let Some(id_str) = args.get(0) {
                match id_str.parse::<u32>() {
                    Ok(id) => task_manager.remove_task(id),
                    Err(_) => println!("Error: Invalid ID. Must be a number."),
                }
            } else {
                println!("Error: 'remove' needs a task ID.");
            }
        }
        "project-add" => {
            let name = args.join(" ");
            if name.is_empty() {
                println!("Error: 'project-add' needs a name.");
            } else {
                task_manager.create_project(name);
            }
        }
        "project-list" => {
            task_manager.list_projects();
        }
        "project-tasks" => {
             let name = args.join(" ");
            if name.is_empty() {
                println!("Error: 'project-tasks' needs a project name.");
            } else {
                task_manager.list_project_tasks(&name);
            }
        }
        "assign" => {
            if let (Some(id_str), Some(project_name)) = (args.get(0), args.get(1)) {
                 match id_str.parse::<u32>() {
                    Ok(id) => task_manager.assign_task_to_project(id, project_name),
                    Err(_) => println!("Error: Invalid ID. Must be a number."),
                }
            } else {
                 println!("Error: 'assign' needs a <task_id> and <project_name>.");
            }
        }
        "help" => print_help(),
        _ => {
            println!("Error: Unknown command '{}'", command);
            print_help();
        }
    }

    // 4. Save tasks to file before exiting
    task_manager.save_to_file(SAVE_FILE);
}

fn print_help() {
    println!("--- Rust Task Manager ---");
    println!("Usage: cargo run -- [COMMAND] [ARGS]");
    println!("\nTask Commands:");
    println!("  list                  List all tasks");
    println!("  add \"<title>\"          Add a new task");
    println!("  done <id>             Mark a task as completed");
    println!("  remove <id>           Remove a task");
    println!("\nProject Commands:");
    println!("  project-add \"<name>\"  Create a new project");
    println!("  project-list          List all projects");
    println!("  project-tasks \"<name>\" List tasks in a project");
    println!("  assign <id> \"<name>\"  Assign a task to a project");
    println!("\nOther:");
    println!("  help                  Show this help message");
}