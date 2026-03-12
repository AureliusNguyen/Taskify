use std::fs;
use std::path::Path;

use crate::task::Task;

pub fn load_tasks(path: &str) -> Vec<Task> {
    if !Path::new(path).exists() {
        return Vec::new();
    }

    let contents = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            println!("Failed to load tasks: {e}");
            return Vec::new();
        }
    };

    match serde_json::from_str(&contents) {
        Ok(tasks) => tasks,
        Err(e) => {
            println!("Failed to parse tasks file: {e}");
            Vec::new()
        }
    }
}

pub fn save_tasks(path: &str, tasks: &[Task]) {
    let json = match serde_json::to_string_pretty(tasks) {
        Ok(j) => j,
        Err(e) => {
            println!("Failed to serialize tasks: {e}");
            return;
        }
    };

    if let Err(e) = fs::write(path, json) {
        println!("Failed to save tasks: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_save_and_load_round_trip() {
        let path = "/tmp/taskify-test-roundtrip.json";
        let tasks = vec![
            Task { id: 1, text: "Buy milk".to_string(), done: false },
            Task { id: 2, text: "Learn Rust".to_string(), done: true },
        ];

        save_tasks(path, &tasks);
        let loaded = load_tasks(path);

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].id, 1);
        assert_eq!(loaded[0].text, "Buy milk");
        assert!(!loaded[0].done);
        assert_eq!(loaded[1].id, 2);
        assert!(loaded[1].done);

        fs::remove_file(path).ok();
    }

    #[test]
    fn test_load_missing_file() {
        let tasks = load_tasks("/tmp/taskify-nonexistent-file.json");
        assert!(tasks.is_empty());
    }
}
