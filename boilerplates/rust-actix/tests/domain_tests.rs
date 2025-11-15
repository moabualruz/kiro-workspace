use rust_actix::domain::entities::{Task, TaskError};
use rust_actix::domain::value_objects::TaskStatus;

#[test]
fn test_create_task() {
    let task = Task::create("Test Task".to_string(), Some("Description".to_string())).unwrap();
    
    assert_eq!(task.title(), "Test Task");
    assert_eq!(task.description(), Some("Description"));
    assert_eq!(task.status(), TaskStatus::Pending);
}

#[test]
fn test_complete_task() {
    let mut task = Task::create("Test Task".to_string(), None).unwrap();
    task.complete().unwrap();
    
    assert_eq!(task.status(), TaskStatus::Completed);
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
