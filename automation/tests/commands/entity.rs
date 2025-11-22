#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_entity_name_valid() {
        let handler = EntityCommandHandler::new();
        assert!(handler.validate_entity_name("User").is_ok());
        assert!(handler.validate_entity_name("UserProfile").is_ok());
        assert!(handler.validate_entity_name("Order123").is_ok());
    }

    #[test]
    fn test_validate_entity_name_invalid() {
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
}

