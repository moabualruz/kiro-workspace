use rust_axum::domain::entities::{Task, TaskError};
use rust_axum::domain::value_objects::TaskStatus;

#[test]
fn test_create_task() {
    let task = Task::create("Test Task".to_string(), Some("Description".to_string())).unwrap();
    
    assert_eq!(task.title(), "Test Task");
    assert_eq!(task.description(), Some("Description"));
    assert_eq!(task.status(), TaskStatus::Pending);
}

#[test]
fn test_create_task_without_description() {
    let task = Task::create("Test Task".to_string(), None).unwrap();
    
    assert_eq!(task.title(), "Test Task");
    assert_eq!(task.description(), None);
}

#[test]
fn test_complete_task() {
    let mut task = Task::create("Test Task".to_string(), None).unwrap();
    task.complete().unwrap();
    
    assert_eq!(task.status(), TaskStatus::Completed);
}

#[test]
fn test_start_task() {
    let mut task = Task::create("Test Task".to_string(), None).unwrap();
    task.start().unwrap();
    
    assert_eq!(task.status(), TaskStatus::InProgress);
}

#[test]
fn test_cancel_task() {
    let mut task = Task::create("Test Task".to_string(), None).unwrap();
    task.cancel().unwrap();
    
    assert_eq!(task.status(), TaskStatus::Cancelled);
}

#[test]
fn test_cannot_complete_completed_task() {
    let mut task = Task::create("Test Task".to_string(), None).unwrap();
    task.complete().unwrap();
    
    let result = task.complete();
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TaskError::InvalidTransition(_, _)));
}

#[test]
fn test_cannot_update_completed_task() {
    let mut task = Task::create("Test Task".to_string(), None).unwrap();
    task.complete().unwrap();
    
    let result = task.update(Some("New Title".to_string()), None);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TaskError::CannotUpdate(_)));
}

#[test]
fn test_validate_title_not_blank() {
    let result = Task::create("   ".to_string(), None);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TaskError::BlankTitle));
}

#[test]
fn test_validate_title_max_length() {
    let long_title = "a".repeat(201);
    let result = Task::create(long_title, None);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TaskError::TitleTooLong));
}

#[test]
fn test_validate_description_max_length() {
    let long_description = "a".repeat(1001);
    let result = Task::create("Test".to_string(), Some(long_description));
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), TaskError::DescriptionTooLong));
}

#[test]
fn test_update_task() {
    let mut task = Task::create("Original".to_string(), None).unwrap();
    task.update(Some("Updated".to_string()), Some("New Description".to_string())).unwrap();
    
    assert_eq!(task.title(), "Updated");
    assert_eq!(task.description(), Some("New Description"));
}
