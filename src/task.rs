use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub text: String,
    pub done: bool,
}

impl Task {
    pub fn new(id: u32, text: String) -> Self {
        Self {
            id,
            text,
            done: false,
        }
    }
}

impl std::fmt::Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let status = if self.done { "DONE" } else { "TODO" };
        write!(f, "{}: {} - {}", self.id, status, self.text)
    }
}
