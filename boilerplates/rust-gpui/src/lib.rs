pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

// Re-export commonly used types
pub use application::{CreateTask, DeleteTask, ListTasks, ToggleTask};
pub use domain::{Task, TaskRepository};
pub use infrastructure::{
    ConflictResolver, ConflictStrategy, NetworkState, NetworkStateManager, SqliteTaskRepository,
    SyncConfig, SyncEngine, SyncOperation, SyncOperationType, SyncQueue, SyncResult, SyncStatus,
};
pub use presentation::{AppState, MainWindow, TaskItem, TaskListView};
