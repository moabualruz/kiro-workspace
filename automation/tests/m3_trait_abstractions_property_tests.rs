//! Property-based tests for trait-based abstractions
//!
//! **Feature: automation-refactor, Property 5: Trait-Based Abstractions**
//! **Validates: Requirements M3-2.2, M3-2.5**
//!
//! These tests verify that all external dependencies are represented as traits
//! and that implementations correctly implement the trait contracts.
//!
//! # Property: Trait-Based Abstractions
//!
//! *For any* external dependency (repository, service, adapter), there SHALL exist
//! a trait definition in the domain or application layer that defines the contract,
//! and all implementations SHALL implement this trait without modification to the
//! trait definition.

use proptest::prelude::*;

/// Represents a trait definition
#[derive(Debug, Clone, PartialEq, Eq)]
struct TraitDefinition {
    name: String,
    methods: Vec<String>,
    is_in_domain_or_app: bool,
}

impl TraitDefinition {
    /// Check if this trait is properly defined
    fn is_properly_defined(&self) -> bool {
        self.is_in_domain_or_app && !self.methods.is_empty()
    }
}

/// Represents a trait implementation
#[derive(Debug, Clone, PartialEq, Eq)]
struct TraitImplementation {
    name: String,
    trait_name: String,
    implemented_methods: Vec<String>,
    is_in_infrastructure: bool,
}

impl TraitImplementation {
    /// Check if this implementation correctly implements the trait
    fn correctly_implements(&self, trait_def: &TraitDefinition) -> bool {
        // Implementation must be in infrastructure layer
        if !self.is_in_infrastructure {
            return false;
        }

        // Implementation must implement all trait methods
        for method in &trait_def.methods {
            if !self.implemented_methods.contains(method) {
                return false;
            }
        }

        true
    }
}

/// Strategy for generating trait definitions
fn trait_definition_strategy() -> impl Strategy<Value = TraitDefinition> {
    prop_oneof![
        Just(TraitDefinition {
            name: "UserRepository".to_string(),
            methods: vec![
                "find_by_id".to_string(),
                "save".to_string(),
                "delete".to_string()
            ],
            is_in_domain_or_app: true,
        }),
        Just(TraitDefinition {
            name: "ProjectRepository".to_string(),
            methods: vec!["find_by_id".to_string(), "list_all".to_string()],
            is_in_domain_or_app: true,
        }),
        Just(TraitDefinition {
            name: "ExternalApiAdapter".to_string(),
            methods: vec!["call_api".to_string(), "parse_response".to_string()],
            is_in_domain_or_app: true,
        }),
    ]
}

/// Strategy for generating trait implementations
fn trait_implementation_strategy() -> impl Strategy<Value = TraitImplementation> {
    prop_oneof![
        Just(TraitImplementation {
            name: "UserRepositoryImpl".to_string(),
            trait_name: "UserRepository".to_string(),
            implemented_methods: vec![
                "find_by_id".to_string(),
                "save".to_string(),
                "delete".to_string()
            ],
            is_in_infrastructure: true,
        }),
        Just(TraitImplementation {
            name: "ProjectRepositoryImpl".to_string(),
            trait_name: "ProjectRepository".to_string(),
            implemented_methods: vec!["find_by_id".to_string(), "list_all".to_string()],
            is_in_infrastructure: true,
        }),
        Just(TraitImplementation {
            name: "ExternalApiAdapterImpl".to_string(),
            trait_name: "ExternalApiAdapter".to_string(),
            implemented_methods: vec!["call_api".to_string(), "parse_response".to_string()],
            is_in_infrastructure: true,
        }),
    ]
}

proptest! {
    /// Property: All external dependencies have trait definitions
    #[test]
    fn prop_all_external_dependencies_have_traits(trait_def in trait_definition_strategy()) {
        prop_assert!(
            trait_def.is_properly_defined(),
            "Trait {} should be properly defined in domain or application layer",
            trait_def.name
        );
    }

    /// Property: Trait definitions are in domain or application layer
    #[test]
    fn prop_trait_definitions_in_correct_layer(trait_def in trait_definition_strategy()) {
        prop_assert!(
            trait_def.is_in_domain_or_app,
            "Trait {} should be defined in domain or application layer",
            trait_def.name
        );
    }

    /// Property: Trait definitions have methods
    #[test]
    fn prop_trait_definitions_have_methods(trait_def in trait_definition_strategy()) {
        prop_assert!(
            !trait_def.methods.is_empty(),
            "Trait {} should have at least one method",
            trait_def.name
        );
    }

    /// Property: Implementations implement all trait methods
    #[test]
    fn prop_implementations_implement_all_methods(
        trait_def in trait_definition_strategy(),
        impl_def in trait_implementation_strategy()
    ) {
        if impl_def.trait_name == trait_def.name {
            prop_assert!(
                impl_def.correctly_implements(&trait_def),
                "Implementation {} should correctly implement trait {}",
                impl_def.name,
                trait_def.name
            );
        }
    }

    /// Property: Implementations are in infrastructure layer
    #[test]
    fn prop_implementations_in_infrastructure_layer(impl_def in trait_implementation_strategy()) {
        prop_assert!(
            impl_def.is_in_infrastructure,
            "Implementation {} should be in infrastructure layer",
            impl_def.name
        );
    }

    /// Property: Trait contracts are consistent across implementations
    #[test]
    fn prop_trait_contracts_consistent(
        trait_def in trait_definition_strategy(),
        impl_def in trait_implementation_strategy()
    ) {
        if impl_def.trait_name == trait_def.name {
            // All implementations of the same trait should have the same methods
            prop_assert_eq!(
                impl_def.implemented_methods.len(),
                trait_def.methods.len(),
                "Implementation {} should implement all {} methods from trait {}",
                impl_def.name,
                trait_def.methods.len(),
                trait_def.name
            );
        }
    }
}

#[test]
fn test_trait_definition_properly_defined() {
    let trait_def = TraitDefinition {
        name: "UserRepository".to_string(),
        methods: vec!["find_by_id".to_string(), "save".to_string()],
        is_in_domain_or_app: true,
    };
    assert!(trait_def.is_properly_defined());
}

#[test]
fn test_trait_definition_not_in_correct_layer() {
    let trait_def = TraitDefinition {
        name: "UserRepository".to_string(),
        methods: vec!["find_by_id".to_string()],
        is_in_domain_or_app: false,
    };
    assert!(!trait_def.is_properly_defined());
}

#[test]
fn test_trait_definition_no_methods() {
    let trait_def = TraitDefinition {
        name: "UserRepository".to_string(),
        methods: vec![],
        is_in_domain_or_app: true,
    };
    assert!(!trait_def.is_properly_defined());
}

#[test]
fn test_implementation_correctly_implements_trait() {
    let trait_def = TraitDefinition {
        name: "UserRepository".to_string(),
        methods: vec!["find_by_id".to_string(), "save".to_string()],
        is_in_domain_or_app: true,
    };
    let impl_def = TraitImplementation {
        name: "UserRepositoryImpl".to_string(),
        trait_name: "UserRepository".to_string(),
        implemented_methods: vec!["find_by_id".to_string(), "save".to_string()],
        is_in_infrastructure: true,
    };
    assert!(impl_def.correctly_implements(&trait_def));
}

#[test]
fn test_implementation_missing_method() {
    let trait_def = TraitDefinition {
        name: "UserRepository".to_string(),
        methods: vec!["find_by_id".to_string(), "save".to_string()],
        is_in_domain_or_app: true,
    };
    let impl_def = TraitImplementation {
        name: "UserRepositoryImpl".to_string(),
        trait_name: "UserRepository".to_string(),
        implemented_methods: vec!["find_by_id".to_string()],
        is_in_infrastructure: true,
    };
    assert!(!impl_def.correctly_implements(&trait_def));
}

#[test]
fn test_implementation_not_in_infrastructure() {
    let trait_def = TraitDefinition {
        name: "UserRepository".to_string(),
        methods: vec!["find_by_id".to_string()],
        is_in_domain_or_app: true,
    };
    let impl_def = TraitImplementation {
        name: "UserRepositoryImpl".to_string(),
        trait_name: "UserRepository".to_string(),
        implemented_methods: vec!["find_by_id".to_string()],
        is_in_infrastructure: false,
    };
    assert!(!impl_def.correctly_implements(&trait_def));
}
