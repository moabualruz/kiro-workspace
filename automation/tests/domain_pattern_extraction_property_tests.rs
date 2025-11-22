//! Property-based tests for domain pattern extraction
//!
//! **Feature: pattern-extraction, Property 3: Domain Pattern Extraction Completeness**
//!
//! Tests verify that the domain pattern extractor correctly identifies:
//! - Entity definitions
//! - Entity relationships with correct cardinality
//! - Domain patterns (Entity Relationship, Value Object, Aggregate Root, Inheritance Hierarchy)
//!
//! **Validates: Requirements F3-1-3.1, F3-1-3.2**

use workspace_tools::learning::pattern_extraction::extractors::domain_extractor::DefaultDomainPatternExtractor;
use workspace_tools::learning::pattern_extraction::models::{
    Cardinality, DomainPatternType, RelationshipType,
};
use workspace_tools::learning::pattern_extraction::traits::DomainPatternExtractor;

// ============================================================================
// Property 3: Domain Pattern Extraction Completeness
// ============================================================================

/// Property: For any code with entity definitions, the system SHALL extract domain patterns
/// with correct pattern type, entity references, and relationship information.
#[tokio::test]
async fn property_domain_pattern_extraction_completeness_entity_relationship() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Simple entity relationship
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

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify entity relationship pattern exists
    let entity_rel_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == DomainPatternType::EntityRelationship);
    assert!(
        entity_rel_pattern.is_some(),
        "Should detect entity relationship pattern"
    );

    let pattern = entity_rel_pattern.unwrap();
    assert!(
        !pattern.entity_references.is_empty(),
        "Should have entity references"
    );
    assert!(
        pattern.entity_references.contains(&"User".to_string()),
        "Should reference User entity"
    );
    assert!(
        pattern.entity_references.contains(&"Order".to_string()),
        "Should reference Order entity"
    );
    assert!(
        !pattern.relationships.is_empty(),
        "Should have relationship information"
    );

    // Verify relationship details
    let relationship = &pattern.relationships[0];
    assert_eq!(
        relationship.from_entity, "Order",
        "Relationship should be from Order"
    );
    assert_eq!(
        relationship.to_entity, "User",
        "Relationship should be to User"
    );
    assert_eq!(
        relationship.relationship_type,
        RelationshipType::OneToOne,
        "Should be one-to-one"
    );
    assert_eq!(
        relationship.cardinality,
        Cardinality::One,
        "Should have One cardinality"
    );
}

/// Property: For any code with one-to-many relationships, cardinality should be detected correctly
#[tokio::test]
async fn property_domain_pattern_extraction_one_to_many_cardinality() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: One-to-many relationship
    let code = r#"
        class Order {
            id: i32,
            items: Vec<OrderItem>,
        }
        
        class OrderItem {
            id: i32,
            order_id: i32,
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Find entity relationship pattern
    let entity_rel_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == DomainPatternType::EntityRelationship);
    assert!(
        entity_rel_pattern.is_some(),
        "Should detect entity relationship pattern"
    );

    let pattern = entity_rel_pattern.unwrap();

    // Find the one-to-many relationship
    let one_to_many = pattern
        .relationships
        .iter()
        .find(|r| r.from_entity == "Order" && r.to_entity == "OrderItem");
    assert!(
        one_to_many.is_some(),
        "Should detect one-to-many relationship"
    );

    let rel = one_to_many.unwrap();
    assert_eq!(
        rel.relationship_type,
        RelationshipType::OneToMany,
        "Should be one-to-many"
    );
    assert_eq!(
        rel.cardinality,
        Cardinality::OneOrMany,
        "Should have OneOrMany cardinality"
    );
}

/// Property: For any code with optional relationships, cardinality should be ZeroOrOne
#[tokio::test]
async fn property_domain_pattern_extraction_optional_cardinality() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Optional relationship
    let code = r#"
        class User {
            id: i32,
            profile: Option<UserProfile>,
        }
        
        class UserProfile {
            id: i32,
            bio: String,
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Find entity relationship pattern
    let entity_rel_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == DomainPatternType::EntityRelationship);
    assert!(
        entity_rel_pattern.is_some(),
        "Should detect entity relationship pattern"
    );

    let pattern = entity_rel_pattern.unwrap();

    // Find the optional relationship
    let optional_rel = pattern
        .relationships
        .iter()
        .find(|r| r.from_entity == "User" && r.to_entity == "UserProfile");
    assert!(
        optional_rel.is_some(),
        "Should detect optional relationship"
    );

    let rel = optional_rel.unwrap();
    assert_eq!(
        rel.cardinality,
        Cardinality::ZeroOrOne,
        "Should have ZeroOrOne cardinality"
    );
}

/// Property: For any code with value objects, the system SHALL detect Value Object pattern
#[tokio::test]
async fn property_domain_pattern_extraction_value_object() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Value object (immutable, no ID)
    let code = r#"
        data class Money {
            amount: f64,
            currency: String,
        }
    "#;

    let result = extractor.extract(code, "kotlin").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Find value object pattern
    let value_object_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == DomainPatternType::ValueObject);
    assert!(
        value_object_pattern.is_some(),
        "Should detect value object pattern"
    );

    let pattern = value_object_pattern.unwrap();
    assert!(
        pattern.entity_references.contains(&"Money".to_string()),
        "Should reference Money entity"
    );
}

/// Property: For any code with aggregate roots, the system SHALL detect Aggregate Root pattern
#[tokio::test]
async fn property_domain_pattern_extraction_aggregate_root() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Aggregate root (has ID and manages other entities)
    let code = r#"
        class Order {
            id: i32,
            items: Vec<OrderItem>,
            total: Money,
        }
        
        class OrderItem {
            id: i32,
            product_id: i32,
        }
        
        data class Money {
            amount: f64,
            currency: String,
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Find aggregate root pattern
    let aggregate_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == DomainPatternType::AggregateRoot);
    assert!(
        aggregate_pattern.is_some(),
        "Should detect aggregate root pattern"
    );

    let pattern = aggregate_pattern.unwrap();
    assert!(
        pattern.entity_references.contains(&"Order".to_string()),
        "Should reference Order as aggregate root"
    );
}

/// Property: For any code with inheritance, the system SHALL detect Inheritance Hierarchy pattern
#[tokio::test]
async fn property_domain_pattern_extraction_inheritance_hierarchy() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Inheritance hierarchy
    let code = r#"
        class Animal {
            name: String,
        }
        
        class Dog extends Animal {
            breed: String,
        }
        
        class Cat extends Animal {
            color: String,
        }
    "#;

    let result = extractor.extract(code, "java").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Find inheritance hierarchy pattern
    let inheritance_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == DomainPatternType::InheritanceHierarchy);
    assert!(
        inheritance_pattern.is_some(),
        "Should detect inheritance hierarchy pattern"
    );

    let pattern = inheritance_pattern.unwrap();
    assert!(
        pattern.entity_references.contains(&"Animal".to_string()),
        "Should reference Animal"
    );
    assert!(
        pattern.entity_references.contains(&"Dog".to_string()),
        "Should reference Dog"
    );
    assert!(
        pattern.entity_references.contains(&"Cat".to_string()),
        "Should reference Cat"
    );
}

/// Property: For any code with multiple entity types, all should be identified
#[tokio::test]
async fn property_domain_pattern_extraction_multiple_entities() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Multiple entities
    let code = r#"
        class User {
            id: i32,
            name: String,
        }
        
        class Order {
            id: i32,
            user: User,
        }
        
        class Product {
            id: i32,
            name: String,
        }
        
        class OrderItem {
            id: i32,
            order: Order,
            product: Product,
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract patterns");

    // Collect all entity references
    let mut all_entities = std::collections::HashSet::new();
    for pattern in &patterns {
        for entity in &pattern.entity_references {
            all_entities.insert(entity.clone());
        }
    }

    // Verify all entities are referenced
    assert!(
        all_entities.contains(&"User".to_string()),
        "Should reference User"
    );
    assert!(
        all_entities.contains(&"Order".to_string()),
        "Should reference Order"
    );
    assert!(
        all_entities.contains(&"Product".to_string()),
        "Should reference Product"
    );
    assert!(
        all_entities.contains(&"OrderItem".to_string()),
        "Should reference OrderItem"
    );
}

/// Property: For any code with complex relationships, all relationships should be detected
#[tokio::test]
async fn property_domain_pattern_extraction_complex_relationships() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Complex relationships
    let code = r#"
        class User {
            id: i32,
            orders: Vec<Order>,
        }
        
        class Order {
            id: i32,
            user: User,
            items: Vec<OrderItem>,
        }
        
        class OrderItem {
            id: i32,
            order: Order,
            product: Product,
        }
        
        class Product {
            id: i32,
            name: String,
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Find entity relationship pattern
    let entity_rel_pattern = patterns
        .iter()
        .find(|p| p.pattern_type == DomainPatternType::EntityRelationship);
    assert!(
        entity_rel_pattern.is_some(),
        "Should detect entity relationship pattern"
    );

    let pattern = entity_rel_pattern.unwrap();

    // Verify multiple relationships are detected
    assert!(
        pattern.relationships.len() >= 3,
        "Should detect at least 3 relationships"
    );

    // Verify relationship types
    let has_one_to_many = pattern
        .relationships
        .iter()
        .any(|r| r.relationship_type == RelationshipType::OneToMany);
    assert!(has_one_to_many, "Should detect one-to-many relationships");
}

/// Property: For any code with no entities, no patterns should be extracted
#[tokio::test]
async fn property_domain_pattern_extraction_no_entities() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Code with no entities
    let code = r#"
        function add(a, b) {
            return a + b;
        }
        
        function multiply(a, b) {
            return a * b;
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();
    // Should extract no patterns or only empty patterns
    let has_entities = patterns.iter().any(|p| !p.entity_references.is_empty());
    assert!(
        !has_entities,
        "Should not extract entity patterns from code without entities"
    );
}

/// Property: For any extracted pattern, entity references should not be empty
#[tokio::test]
async fn property_domain_pattern_extraction_entity_references_not_empty() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Entity with relationships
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

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // For each pattern with relationships, entity references should not be empty
    for pattern in patterns {
        if !pattern.relationships.is_empty() {
            assert!(
                !pattern.entity_references.is_empty(),
                "Pattern with relationships should have entity references"
            );
        }
    }
}

/// Property: For any relationship, both from_entity and to_entity should be non-empty
#[tokio::test]
async fn property_domain_pattern_extraction_relationship_entities_not_empty() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Entity relationships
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

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // For each relationship, verify both entities are specified
    for pattern in patterns {
        for relationship in &pattern.relationships {
            assert!(
                !relationship.from_entity.is_empty(),
                "from_entity should not be empty"
            );
            assert!(
                !relationship.to_entity.is_empty(),
                "to_entity should not be empty"
            );
            assert_ne!(
                relationship.from_entity, relationship.to_entity,
                "from_entity and to_entity should be different"
            );
        }
    }
}

/// Property: For any cardinality, it should be one of the valid values
#[tokio::test]
async fn property_domain_pattern_extraction_valid_cardinality() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Various cardinalities
    let code = r#"
        class User {
            id: i32,
            profile: Option<UserProfile>,
            orders: Vec<Order>,
        }
        
        class UserProfile {
            id: i32,
        }
        
        class Order {
            id: i32,
            user: User,
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Verify all cardinalities are valid
    for pattern in patterns {
        for relationship in &pattern.relationships {
            // All cardinalities should be one of the valid values
            match relationship.cardinality {
                Cardinality::ZeroOrOne
                | Cardinality::One
                | Cardinality::ZeroOrMany
                | Cardinality::OneOrMany => {
                    // Valid cardinality
                }
            }
        }
    }
}

/// Property: For any relationship type, it should be consistent with cardinality
#[tokio::test]
async fn property_domain_pattern_extraction_relationship_type_consistency() {
    let extractor = DefaultDomainPatternExtractor::new();

    // Test case: Relationship type consistency
    let code = r#"
        class User {
            id: i32,
            profile: Option<UserProfile>,
            orders: Vec<Order>,
        }
        
        class UserProfile {
            id: i32,
        }
        
        class Order {
            id: i32,
        }
    "#;

    let result = extractor.extract(code, "rust").await;
    assert!(result.is_ok(), "Extraction should succeed");

    let patterns = result.unwrap();

    // Verify relationship type is consistent with cardinality
    for pattern in patterns {
        for relationship in &pattern.relationships {
            match relationship.cardinality {
                Cardinality::One | Cardinality::ZeroOrOne => {
                    assert_eq!(
                        relationship.relationship_type,
                        RelationshipType::OneToOne,
                        "One/ZeroOrOne cardinality should be OneToOne relationship"
                    );
                }
                Cardinality::OneOrMany | Cardinality::ZeroOrMany => {
                    assert_eq!(
                        relationship.relationship_type,
                        RelationshipType::OneToMany,
                        "OneOrMany/ZeroOrMany cardinality should be OneToMany relationship"
                    );
                }
            }
        }
    }
}
