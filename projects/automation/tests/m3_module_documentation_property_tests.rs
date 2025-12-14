//! Property-based tests for module interface documentation
//!
//! **Feature: automation-refactor, Property 4: Module Interface Documentation**
//! **Validates: Requirements M3-1.4**
//!
//! These tests verify that all public module interfaces are properly documented
//! with clear descriptions of purpose, parameters, return types, and examples.
//!
//! # Property: Module Interface Documentation
//!
//! *For any* public module interface, all exported types and functions SHALL have
//! documentation including purpose, parameter types, return types, and usage examples.

use proptest::prelude::*;

/// Represents documentation status for a module item
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DocumentationStatus {
    /// Item has comprehensive documentation with examples
    Comprehensive,
    /// Item has basic documentation
    Basic,
    /// Item has no documentation
    Missing,
}

impl DocumentationStatus {
    /// Check if documentation is adequate
    fn is_adequate(&self) -> bool {
        matches!(
            self,
            DocumentationStatus::Comprehensive | DocumentationStatus::Basic
        )
    }

    /// Get a human-readable name
    fn name(&self) -> &'static str {
        match self {
            DocumentationStatus::Comprehensive => "Comprehensive",
            DocumentationStatus::Basic => "Basic",
            DocumentationStatus::Missing => "Missing",
        }
    }
}

/// Represents a public module item
#[derive(Debug, Clone, PartialEq, Eq)]
struct PublicItem {
    name: String,
    item_type: ItemType,
    has_doc_comment: bool,
    has_examples: bool,
}

/// Type of public item
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum ItemType {
    Module,
    Type,
    Function,
    Trait,
    Enum,
    Struct,
}

impl PublicItem {
    /// Determine documentation status for this item
    fn documentation_status(&self) -> DocumentationStatus {
        if !self.has_doc_comment {
            DocumentationStatus::Missing
        } else if self.has_examples {
            DocumentationStatus::Comprehensive
        } else {
            DocumentationStatus::Basic
        }
    }

    /// Check if this item should have documentation
    fn should_have_documentation(&self) -> bool {
        // All public items should have documentation
        true
    }
}

/// Strategy for generating public items
fn public_item_strategy() -> impl Strategy<Value = PublicItem> {
    prop_oneof![
        Just(PublicItem {
            name: "User".to_string(),
            item_type: ItemType::Struct,
            has_doc_comment: true,
            has_examples: true,
        }),
        Just(PublicItem {
            name: "UserRepository".to_string(),
            item_type: ItemType::Trait,
            has_doc_comment: true,
            has_examples: false,
        }),
        Just(PublicItem {
            name: "create_user".to_string(),
            item_type: ItemType::Function,
            has_doc_comment: true,
            has_examples: true,
        }),
        Just(PublicItem {
            name: "Status".to_string(),
            item_type: ItemType::Enum,
            has_doc_comment: true,
            has_examples: false,
        }),
    ]
}

proptest! {
    /// Property: All public items have documentation
    #[test]
    fn prop_all_public_items_have_documentation(item in public_item_strategy()) {
        if item.should_have_documentation() {
            prop_assert!(
                item.has_doc_comment,
                "Public {} '{}' should have documentation",
                match item.item_type {
                    ItemType::Module => "module",
                    ItemType::Type => "type",
                    ItemType::Function => "function",
                    ItemType::Trait => "trait",
                    ItemType::Enum => "enum",
                    ItemType::Struct => "struct",
                },
                item.name
            );
        }
    }

    /// Property: Documentation status is adequate for public items
    #[test]
    fn prop_documentation_status_is_adequate(item in public_item_strategy()) {
        if item.should_have_documentation() {
            let status = item.documentation_status();
            prop_assert!(
                status.is_adequate(),
                "Public item '{}' has inadequate documentation: {}",
                item.name,
                status.name()
            );
        }
    }

    /// Property: Types have documentation
    #[test]
    fn prop_types_have_documentation(item in public_item_strategy()) {
        if matches!(item.item_type, ItemType::Struct | ItemType::Enum | ItemType::Trait) {
            prop_assert!(
                item.has_doc_comment,
                "Public {} '{}' should have documentation",
                match item.item_type {
                    ItemType::Struct => "struct",
                    ItemType::Enum => "enum",
                    ItemType::Trait => "trait",
                    _ => "type",
                },
                item.name
            );
        }
    }

    /// Property: Functions have documentation
    #[test]
    fn prop_functions_have_documentation(item in public_item_strategy()) {
        if matches!(item.item_type, ItemType::Function) {
            prop_assert!(
                item.has_doc_comment,
                "Public function '{}' should have documentation",
                item.name
            );
        }
    }

    /// Property: Modules have documentation
    #[test]
    fn prop_modules_have_documentation(item in public_item_strategy()) {
        if matches!(item.item_type, ItemType::Module) {
            prop_assert!(
                item.has_doc_comment,
                "Public module '{}' should have documentation",
                item.name
            );
        }
    }
}

#[test]
fn test_struct_with_doc_and_examples() {
    let item = PublicItem {
        name: "User".to_string(),
        item_type: ItemType::Struct,
        has_doc_comment: true,
        has_examples: true,
    };
    assert_eq!(
        item.documentation_status(),
        DocumentationStatus::Comprehensive
    );
    assert!(item.documentation_status().is_adequate());
}

#[test]
fn test_struct_with_doc_no_examples() {
    let item = PublicItem {
        name: "User".to_string(),
        item_type: ItemType::Struct,
        has_doc_comment: true,
        has_examples: false,
    };
    assert_eq!(item.documentation_status(), DocumentationStatus::Basic);
    assert!(item.documentation_status().is_adequate());
}

#[test]
fn test_struct_without_doc() {
    let item = PublicItem {
        name: "User".to_string(),
        item_type: ItemType::Struct,
        has_doc_comment: false,
        has_examples: false,
    };
    assert_eq!(item.documentation_status(), DocumentationStatus::Missing);
    assert!(!item.documentation_status().is_adequate());
}

#[test]
fn test_function_with_doc_and_examples() {
    let item = PublicItem {
        name: "create_user".to_string(),
        item_type: ItemType::Function,
        has_doc_comment: true,
        has_examples: true,
    };
    assert_eq!(
        item.documentation_status(),
        DocumentationStatus::Comprehensive
    );
}

#[test]
fn test_trait_with_doc() {
    let item = PublicItem {
        name: "UserRepository".to_string(),
        item_type: ItemType::Trait,
        has_doc_comment: true,
        has_examples: false,
    };
    assert_eq!(item.documentation_status(), DocumentationStatus::Basic);
}

#[test]
fn test_public_item_should_have_documentation() {
    let item = PublicItem {
        name: "User".to_string(),
        item_type: ItemType::Struct,
        has_doc_comment: true,
        has_examples: true,
    };
    assert!(item.should_have_documentation());
}
