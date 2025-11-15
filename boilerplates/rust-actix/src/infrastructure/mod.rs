pub mod persistence;
pub mod schema;

use diesel::r2d2::{self, ConnectionManager};
use diesel::PgConnection;
use std::sync::Arc;

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub task_repository: Arc<dyn crate::domain::repositories::TaskRepository>,
}

impl AppState {
    pub fn new(pool: DbPool) -> Self {
        let task_repository = Arc::new(persistence::DieselTaskRepository::new(pool.clone()));
        Self {
            pool,
            task_repository,
        }
    }
}
