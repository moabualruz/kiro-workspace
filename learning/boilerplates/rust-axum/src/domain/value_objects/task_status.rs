use serde::{Deserialize, Serialize};

/// Value object representing the status of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}

impl TaskStatus {
    pub fn can_transition_to(&self, new_status: TaskStatus) -> bool {
        match self {
            TaskStatus::Pending => matches!(new_status, TaskStatus::InProgress | TaskStatus::Cancelled),
            TaskStatus::InProgress => matches!(new_status, TaskStatus::Completed | TaskStatus::Cancelled),
            TaskStatus::Completed | TaskStatus::Cancelled => false,
        }
    }
}

impl Default for TaskStatus {
    fn default() -> Self {
        TaskStatus::Pending
    }
}
