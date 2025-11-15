use rust_gpui_app::{
    CreateTask, DeleteTask, ListTasks, SqliteTaskRepository, SyncConfig, SyncEngine,
    SyncOperation, SyncOperationType, SyncQueue, ToggleTask, NetworkStateManager,
};
use std::sync::Arc;

#[test]
fn test_full_task_workflow() {
    // Create in-memory repository
    let repository = Arc::new(SqliteTaskRepository::in_memory().unwrap());

    // Create use cases
    let create_task = CreateTask::new(repository.clone());
    let list_tasks = ListTasks::new(repository.clone());
    let toggle_task = ToggleTask::new(repository.clone());
    let delete_task = DeleteTask::new(repository.clone());

    // Create a task
    let task = create_task
        .execute("Test Task".to_string(), Some("Description".to_string()))
        .unwrap();

    // List tasks
    let tasks = list_tasks.execute().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].title(), "Test Task");
    assert!(!tasks[0].is_completed());

    // Toggle completion
    toggle_task.execute(task.id()).unwrap();

    // Verify completion
    let tasks = list_tasks.execute().unwrap();
    assert!(tasks[0].is_completed());

    // Delete task
    delete_task.execute(task.id()).unwrap();

    // Verify deletion
    let tasks = list_tasks.execute().unwrap();
    assert_eq!(tasks.len(), 0);
}

#[test]
fn test_sync_queue() {
    // Create in-memory database
    let conn = Arc::new(std::sync::Mutex::new(
        rusqlite::Connection::open_in_memory().unwrap(),
    ));

    let queue = SyncQueue::new(conn).unwrap();

    // Create a sync operation
    let operation = SyncOperation::new(
        SyncOperationType::Create,
        "Task".to_string(),
        uuid::Uuid::new_v4(),
        r#"{"title":"Test"}"#.to_string(),
    );

    // Enqueue operation
    queue.enqueue(&operation).unwrap();

    // Check count
    assert_eq!(queue.count().unwrap(), 1);

    // Get pending operations
    let pending = queue.get_pending().unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].entity_type(), "Task");

    // Dequeue operation
    queue.dequeue(operation.id()).unwrap();

    // Verify empty
    assert_eq!(queue.count().unwrap(), 0);
}

#[tokio::test]
async fn test_sync_engine() {
    // Create in-memory database
    let conn = Arc::new(std::sync::Mutex::new(
        rusqlite::Connection::open_in_memory().unwrap(),
    ));

    let queue = Arc::new(SyncQueue::new(conn).unwrap());
    let network_manager = Arc::new(NetworkStateManager::new());
    let config = SyncConfig::default();

    let sync_engine = SyncEngine::new(queue.clone(), network_manager.clone(), config);

    // Queue some operations
    let op1 = SyncOperation::new(
        SyncOperationType::Create,
        "Task".to_string(),
        uuid::Uuid::new_v4(),
        r#"{"title":"Task 1"}"#.to_string(),
    );

    let op2 = SyncOperation::new(
        SyncOperationType::Update,
        "Task".to_string(),
        uuid::Uuid::new_v4(),
        r#"{"title":"Task 2"}"#.to_string(),
    );

    sync_engine.queue_operation(op1).unwrap();
    sync_engine.queue_operation(op2).unwrap();

    // Check status before sync
    let status = sync_engine.get_status().unwrap();
    assert_eq!(status.pending_operations, 2);

    // Perform sync
    let result = sync_engine.sync().await.unwrap();
    assert_eq!(result.processed, 2);
    assert_eq!(result.succeeded, 2);
    assert_eq!(result.failed, 0);

    // Check status after sync
    let status = sync_engine.get_status().unwrap();
    assert_eq!(status.pending_operations, 0);
}

#[test]
fn test_offline_first_workflow() {
    // Create in-memory repository
    let repository = Arc::new(SqliteTaskRepository::in_memory().unwrap());
    let create_task = CreateTask::new(repository.clone());
    let list_tasks = ListTasks::new(repository.clone());

    // Create tasks while "offline"
    create_task
        .execute("Offline Task 1".to_string(), None)
        .unwrap();
    create_task
        .execute("Offline Task 2".to_string(), None)
        .unwrap();

    // Verify tasks are stored locally
    let tasks = list_tasks.execute().unwrap();
    assert_eq!(tasks.len(), 2);

    // Tasks should be available immediately, even without network
    assert_eq!(tasks[0].title(), "Offline Task 1");
    assert_eq!(tasks[1].title(), "Offline Task 2");
}
