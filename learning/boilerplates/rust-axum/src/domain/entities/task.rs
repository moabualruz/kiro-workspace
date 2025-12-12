use crate::domain::value_objects::{TaskId, TaskStatus};
use chrono::{DateTime, Utc};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TaskError {
    #[error("Task title cannot be blank")]
    BlankTitle,
    #[error("Task title cannot exceed 200 characters")]
    TitleTooLong,
    #[error("Task description cannot exceed 1000 characters")]
    DescriptionTooLong,
    #[error("Cannot transition from {0:?} to {1:?}")]
    InvalidTransition(TaskStatus, TaskStatus),
    #[error("Cannot update task with status {0:?}")]
    CannotUpdate(TaskStatus),
}

/// Task entity representing a unit of work.
#[derive(Debug, Clone)]
pub struct Task {
    id: TaskId,
    title: String,
    description: Option<String>,
    status: TaskStatus,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Task {
    pub fn create(title: String, description: Option<String>) -> Result<Self, TaskError> {
        Self::validate_title(&title)?;
        Self::validate_description(&description)?;

        let now = Utc::now();
        Ok(Self {
            id: TaskId::generate(),
            title,
            description,
            status: TaskStatus::Pending,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn complete(&mut self) -> Result<(), TaskError> {
        if !self.status.can_transition_to(TaskStatus::Completed) {
            return Err(TaskError::InvalidTransition(self.status, TaskStatus::Completed));
        }
        self.status = TaskStatus::Completed;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn start(&mut self) -> Result<(), TaskError> {
        if !self.status.can_transition_to(TaskStatus::InProgress) {
            return Err(TaskError::InvalidTransition(self.status, TaskStatus::InProgress));
        }
        self.status = TaskStatus::InProgress;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), TaskError> {
        if !self.status.can_transition_to(TaskStatus::Cancelled) {
            return Err(TaskError::InvalidTransition(self.status, TaskStatus::Cancelled));
        }
        self.status = TaskStatus::Cancelled;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn update(&mut self, new_title: Option<String>, new_description: Option<String>) -> Result<(), TaskError> {
        if matches!(self.status, TaskStatus::Completed | TaskStatus::Cancelled) {
            return Err(TaskError::CannotUpdate(self.status));
        }

        if let Some(title) = new_title {
            Self::validate_title(&title)?;
            self.title = title;
        }

        if let Some(desc) = new_description {
            Self::validate_description(&Some(desc.clone()))?;
            self.description = Some(desc);
        }

        self.updated_at = Utc::now();
        Ok(())
    }

    fn validate_title(title: &str) -> Result<(), TaskError> {
        if title.trim().is_empty() {
            return Err(TaskError::BlankTitle);
        }
        if title.len() > 200 {
            return Err(TaskError::TitleTooLong);
        }
        Ok(())
    }

    fn validate_description(description: &Option<String>) -> Result<(), TaskError> {
        if let Some(desc) = description {
            if desc.len() > 1000 {
                return Err(TaskError::DescriptionTooLong);
            }
        }
        Ok(())
    }

    // Getters
    pub fn id(&self) -> TaskId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn status(&self) -> TaskStatus {
        self.status
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}
