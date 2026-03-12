use std::io::{self, Write};

use clap::{Parser, Subcommand};

use crate::task::Task;
use crate::storage::{load_tasks, save_tasks};

fn confirm(prompt: &str) -> bool {
    print!("{prompt} (y/n): ");
    io::stdout().flush().ok();
    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();
    matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
}

const TASK_FILE: &str = "tasks.json";

#[derive(Parser)]
#[command(name = "TaskCargo", about = "A CLI task tracker")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Add {
        text: Vec<String>,
    },
    List {
        filter: Option<String>,
    },
    Done {
        id: u32,
    },
    Undone {
        id: u32,
    },
    Rm {
        id: String,
    },
    Search {
        query: String,
    },
}

fn next_id(tasks: &[Task]) -> u32 {
    tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

pub fn run(cli: Cli) {
    let mut tasks = load_tasks(TASK_FILE);

    match cli.command {
        Commands::Add { text } => {
            let full_text = text.join(" ");
            for piece in full_text.split(',') {
                let trimmed = piece.trim();
                if !trimmed.is_empty() {
                    let id = next_id(&tasks);
                    tasks.push(Task::new(id, trimmed.to_string()));
                    println!("Task added with id: {id}");
                }
            }
            save_tasks(TASK_FILE, &tasks);
        }

        Commands::List { filter } => {
            let filtered: Vec<&Task> = match filter.as_deref() {
                Some("done") => tasks.iter().filter(|t| t.done).collect(),
                Some("todo") => tasks.iter().filter(|t| !t.done).collect(),
                Some(term) => tasks
                    .iter()
                    .filter(|t| t.text.to_lowercase().contains(&term.to_lowercase()))
                    .collect(),
                None => tasks.iter().collect(),
            };

            if filtered.is_empty() {
                println!("No tasks found.");
            } else {
                for task in filtered {
                    println!("{task}");
                }
            }
        }

        Commands::Done { id } => {
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                task.done = true;
                println!("Task marked as done: {id}");
                save_tasks(TASK_FILE, &tasks);
            } else {
                println!("Task with ID {id} not found.");
            }
        }

        Commands::Undone { id } => {
            if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                task.done = false;
                println!("Task marked as undone: {id}");
                save_tasks(TASK_FILE, &tasks);
            } else {
                println!("Task with ID {id} not found.");
            }
        }

        Commands::Rm { id } => {
            if id == "done" {
                let count = tasks.iter().filter(|t| t.done).count();
                if count == 0 {
                    println!("No done tasks to remove.");
                } else {
                    tasks.retain(|t| !t.done);
                    println!("Removed {count} done task(s).");
                    save_tasks(TASK_FILE, &tasks);
                }
            } else {
                let id: u32 = match id.parse() {
                    Ok(n) => n,
                    Err(_) => {
                        println!("'{id}' is not a valid task ID. Use a number or 'done'.");
                        return;
                    }
                };
                let task = tasks.iter().find(|t| t.id == id);
                match task {
                    Some(t) if !t.done => {
                        if !confirm(&format!("Task {id} is not marked as DONE. Remove anyway?")) {
                            println!("Cancelled.");
                            return;
                        }
                        tasks.retain(|t| t.id != id);
                        println!("Task removed: {id}");
                        save_tasks(TASK_FILE, &tasks);
                    }
                    Some(_) => {
                        tasks.retain(|t| t.id != id);
                        println!("Task removed: {id}");
                        save_tasks(TASK_FILE, &tasks);
                    }
                    None => {
                        println!("Task with ID {id} not found.");
                    }
                }
            }
        }

        Commands::Search { query } => {
            let results: Vec<&Task> = tasks
                .iter()
                .filter(|t| t.text.to_lowercase().contains(&query.to_lowercase()))
                .collect();

            if results.is_empty() {
                println!("No tasks matching '{query}'.");
            } else {
                for task in results {
                    println!("{task}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_id_empty() {
        assert_eq!(next_id(&[]), 1);
    }

    #[test]
    fn test_next_id_with_tasks() {
        let tasks = vec![
            Task::new(1, "a".to_string()),
            Task::new(5, "b".to_string()),
            Task::new(3, "c".to_string()),
        ];
        assert_eq!(next_id(&tasks), 6);
    }

    #[test]
    fn test_comma_split() {
        let input = "eat food, eat meat, sleep";
        let pieces: Vec<&str> = input.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        assert_eq!(pieces, vec!["eat food", "eat meat", "sleep"]);
    }
}
