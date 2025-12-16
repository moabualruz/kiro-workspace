pub mod persistence;

use sqlx::PgPool;
use std::sync::Arc;

/// Application state containing shared resources.
#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<sqlx::PgPool>,
    pub task_repository: Arc<dyn crate::domain::repositories::TaskRepository>,
}

impl AppState {
    pub fn new(pool: Arc<sqlx::PgPool>) -> Self {
        let task_repository = Arc::new(persistence::SqlxTaskRepository::new(pool.clone()));
        Self {
            pool,
            task_repository,
        }
    }
}
