#[cfg(test)]
mod tests {
    use super::*;
    use tests::test_utils::create_test_container;

    #[test]
    fn test_validate_entity_name_valid() {
        // Create handler with DI (no dependencies needed for validation tests)
        let handler = EntityCommandHandler::new();
        assert!(handler.validate_entity_name("User").is_ok());
        assert!(handler.validate_entity_name("UserProfile").is_ok());
        assert!(handler.validate_entity_name("Order123").is_ok());
    }

    #[test]
    fn test_validate_entity_name_invalid() {
        // Create handler with DI (no dependencies needed for validation tests)
        let handler = EntityCommandHandler::new();
        assert!(handler.validate_entity_name("user").is_err());
        assert!(handler.validate_entity_name("user-profile").is_err());
        assert!(handler.validate_entity_name("123User").is_err());
    }

    #[test]
    fn test_field_type_display() {
        assert_eq!(FieldType::String.to_string(), "string");
        assert_eq!(FieldType::Integer.to_string(), "integer");
        assert_eq!(FieldType::Boolean.to_string(), "boolean");
        assert_eq!(FieldType::Timestamp.to_string(), "timestamp");
    }

    #[test]
    fn test_relationship_type_display() {
        assert_eq!(RelationshipType::OneToOne.to_string(), "one-to-one");
        assert_eq!(RelationshipType::OneToMany.to_string(), "one-to-many");
        assert_eq!(RelationshipType::ManyToMany.to_string(), "many-to-many");
    }

    #[tokio::test]
    async fn test_entity_handler_with_injected_generator() {
        // Create test container with mock code generator
        let container = create_test_container().await.expect("Failed to create test container");
        let generator = container.get_code_generator();

        // Create handler with injected generator
        let handler = EntityCommandHandler::with_code_generator(generator);

        // Verify handler was created successfully
        assert!(handler.validate_entity_name("User").is_ok());
    }
}

