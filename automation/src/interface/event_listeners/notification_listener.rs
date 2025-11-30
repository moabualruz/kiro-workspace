//! Notification event listener.
//!
//! This module provides an event listener that sends notifications for important domain events.

use super::EventListener;

/// Notification event listener
pub struct NotificationEventListener;

impl EventListener for NotificationEventListener {
    fn on_event(&self, event_type: &str, event_data: &str) -> Result<(), String> {
        // Send notification based on event type
        match event_type {
            "UserCreated" => {
                println!("✓ New user created: {}", event_data);
            },
            "ProjectCreated" => {
                println!("✓ New project created: {}", event_data);
            },
            "EntityCreated" => {
                println!("✓ New entity created: {}", event_data);
            },
            "Error" => {
                eprintln!("✗ Error occurred: {}", event_data);
            },
            _ => {
                println!("ℹ Event: {}: {}", event_type, event_data);
            },
        }
        Ok(())
    }
}

impl NotificationEventListener {
    /// Create a new notification event listener
    pub fn new() -> Self {
        Self
    }
}

impl Default for NotificationEventListener {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_on_user_created_event() {
        let listener = NotificationEventListener::new();
        let result = listener.on_event("UserCreated", "user@example.com");
        assert!(result.is_ok());
    }

    #[test]
    fn test_on_project_created_event() {
        let listener = NotificationEventListener::new();
        let result = listener.on_event("ProjectCreated", "my-project");
        assert!(result.is_ok());
    }

    #[test]
    fn test_on_error_event() {
        let listener = NotificationEventListener::new();
        let result = listener.on_event("Error", "Something went wrong");
        assert!(result.is_ok());
    }
}
