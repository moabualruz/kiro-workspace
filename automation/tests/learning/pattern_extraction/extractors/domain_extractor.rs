#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identify_entity_definitions() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class User {
                id: i32,
                name: String,
            }
            
            class Order {
                id: i32,
                user_id: i32,
            }
        "#;

        let entities = extractor.identify_entity_definitions(code);
        assert_eq!(entities.len(), 2);
        assert!(entities.iter().any(|e| e.name == "User"));
        assert!(entities.iter().any(|e| e.name == "Order"));
    }

    #[test]
    fn test_extract_entity_properties() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class User {
                id: i32,
                name: String,
                email: String,
            }
        "#;

        let properties = extractor.extract_entity_properties(code, "User");
        assert!(!properties.is_empty());
        assert!(properties.iter().any(|p| p.contains("id")));
    }

    #[test]
    fn test_classify_entity_as_value_object() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            data class Money {
                amount: f64,
                currency: String,
            }
        "#;

        let entity_type = extractor.classify_entity("Money", &["amount".to_string(), "currency".to_string()], code);
        assert_eq!(entity_type, EntityType::ValueObject);
    }

    #[test]
    fn test_classify_entity_as_aggregate_root() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class Order {
                id: i32,
                items: Vec<OrderItem>,
            }
        "#;

        let entity_type = extractor.classify_entity("Order", &["id".to_string(), "items".to_string()], code);
        assert_eq!(entity_type, EntityType::AggregateRoot);
    }

    #[test]
    fn test_detect_cardinality_one_to_many() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class Order {
                items: Vec<OrderItem>,
            }
        "#;

        let cardinality = extractor.detect_cardinality(code, "items", "OrderItem");
        assert_eq!(cardinality, Cardinality::OneOrMany);
    }

    #[test]
    fn test_detect_cardinality_zero_or_one() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class User {
                profile: Option<UserProfile>,
            }
        "#;

        let cardinality = extractor.detect_cardinality(code, "profile", "UserProfile");
        assert_eq!(cardinality, Cardinality::ZeroOrOne);
    }

    #[test]
    fn test_detect_entity_relationship_pattern() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class User {
                id: i32,
                name: String,
            }
            
            class Order {
                id: i32,
                user: User,
            }
        "#;

        let pattern = extractor.detect_entity_relationship_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, DomainPatternType::EntityRelationship);
    }

    #[test]
    fn test_detect_value_object_pattern() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            data class Money {
                amount: f64,
                currency: String,
            }
        "#;

        let pattern = extractor.detect_value_object_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, DomainPatternType::ValueObject);
    }

    #[test]
    fn test_detect_aggregate_root_pattern() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class Order {
                id: i32,
                items: Vec<OrderItem>,
            }
        "#;

        let pattern = extractor.detect_aggregate_root_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, DomainPatternType::AggregateRoot);
    }

    #[test]
    fn test_detect_inheritance_hierarchy_pattern() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class Animal {
                name: String,
            }
            
            class Dog extends Animal {
                breed: String,
            }
        "#;

        let pattern = extractor.detect_inheritance_hierarchy_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, DomainPatternType::InheritanceHierarchy);
    }

    #[tokio::test]
    async fn test_extract_multiple_patterns() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class User {
                id: i32,
                name: String,
            }
            
            data class Money {
                amount: f64,
                currency: String,
            }
            
            class Order {
                id: i32,
                user: User,
                items: Vec<OrderItem>,
            }
        "#;

        let result = extractor.extract(code, "rust").await;
        assert!(result.is_ok());
        
        let patterns = result.unwrap();
        assert!(!patterns.is_empty());
    }

    #[test]
    fn test_is_keyword() {
        let extractor = DefaultDomainPatternExtractor::new();
        assert!(extractor.is_keyword("fn"));
        assert!(extractor.is_keyword("class"));
        assert!(extractor.is_keyword("return"));
        assert!(!extractor.is_keyword("myVariable"));
    }

    #[test]
    fn test_is_property_of_type() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class Order {
                user: User,
            }
        "#;

        let is_property = extractor.is_property_of_type(code, "user", "User");
        assert!(is_property);
    }

    #[test]
    fn test_identify_entities() {
        let extractor = DefaultDomainPatternExtractor::new();
        let code = r#"
            class User {
                id: i32,
            }
            
            class Order {
                id: i32,
            }
        "#;

        let result = extractor.identify_entities(code);
        assert!(result.is_ok());
        
        let entities = result.unwrap();
        assert_eq!(entities.len(), 2);
        assert!(entities.contains(&"User".to_string()));
        assert!(entities.contains(&"Order".to_string()));
    }
}

