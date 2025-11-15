use crate::application::dto::{CreateTaskRequest, TaskResponse};
use crate::domain::entities::Task;
use crate::domain::repositories::TaskRepository;
use crate::domain::value_objects::TaskId;
use std::sync::Arc;

pub struct CreateTaskUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl CreateTaskUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, request: CreateTaskRequest) -> anyhow::Result<TaskResponse> {
        let task = Task::create(request.title, request.description)?;
        self.repository.save(&task)?;
        Ok(task.into())
    }
}

pub struct GetTaskUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl GetTaskUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, id: TaskId) -> anyhow::Result<Option<TaskResponse>> {
        let task = self.repository.find_by_id(id)?;
        Ok(task.map(|t| t.into()))
    }
}

pub struct ListTasksUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl ListTasksUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) -> anyhow::Result<Vec<TaskResponse>> {
        let tasks = self.repository.find_all()?;
        Ok(tasks.into_iter().map(|t| t.into()).collect())
    }
}

pub struct CompleteTaskUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl CompleteTaskUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, id: TaskId) -> anyhow::Result<Option<TaskResponse>> {
        let mut task = match self.repository.find_by_id(id)? {
            Some(task) => task,
            None => return Ok(None),
        };

        task.complete()?;
        self.repository.save(&task)?;
        Ok(Some(task.into()))
    }
}

pub struct DeleteTaskUseCase {
    repository: Arc<dyn TaskRepository>,
}

impl DeleteTaskUseCase {
    pub fn new(repository: Arc<dyn TaskRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, id: TaskId) -> anyhow::Result<bool> {
        self.repository.delete_by_id(id)
    }
}
