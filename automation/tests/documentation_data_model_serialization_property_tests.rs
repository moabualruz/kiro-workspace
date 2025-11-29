//! Property-based tests for documentation data model serialization round-trip
//!
//! **Feature: f27-documentation, Property 1: Data model serialization round-trip**
//!
//! This test verifies the correctness property of data model serialization:
//! - Property 1: Data model serialization round-trip - For any valid data model,
//!   serializing then deserializing should produce an equivalent value

use proptest::prelude::*;
use workspace_tools::documentation::models::*;

// ============================================================================
// Generators for property-based testing
// ============================================================================

/// Generate a random CodeExample
fn arb_code_example() -> impl Strategy<Value = CodeExample> {
    (
        "[a-zA-Z0-9_]{1,30}",
        "fn main\\(\\) \\{[a-zA-Z0-9_\\s]*\\}",
        "(rust|python|typescript|go)",
    )
        .prop_map(|(title, code, language)| {
            CodeExample::new(title.to_string(), code.to_string(), language.to_string())
        })
}

/// Generate a random Parameter
fn arb_parameter() -> impl Strategy<Value = Parameter> {
    (
        "[a-z_]{1,20}",
        "(String|i32|bool|Vec|Option)",
    )
        .prop_map(|(name, param_type)| {
            Parameter::new(name.to_string(), param_type.to_string())
        })
}

/// Generate a random CommandOption
fn arb_command_option() -> impl Strategy<Value = CommandOption> {
    (
        "[a-z_]{1,20}",
        "--[a-z_]{1,20}",
        "[a-z ]{1,50}",
    )
        .prop_map(|(name, long_flag, description)| {
            CommandOption::new(
                name.to_string(),
                long_flag.to_string(),
                description.to_string(),
            )
        })
}

/// Generate a random ReadmeInfo
fn arb_readme_info() -> impl Strategy<Value = ReadmeInfo> {
    (
        "[a-z-]{1,20}",
        "[a-z ]{1,50}",
    )
        .prop_map(|(project_name, description)| {
            ReadmeInfo::new(project_name.to_string(), description.to_string())
        })
}

/// Generate a random CliCommand
fn arb_cli_command() -> impl Strategy<Value = CliCommand> {
    (
        "[a-z-]{1,20}",
        "[a-z ]{1,50}",
        "(util|core|admin)",
    )
        .prop_map(|(name, description, category)| {
            CliCommand::new(name.to_string(), description.to_string(), category.to_string())
        })
}

/// Generate a random Component
fn arb_component() -> impl Strategy<Value = Component> {
    (
        "[A-Z][a-zA-Z]{1,20}",
        "[a-z ]{1,50}",
    )
        .prop_map(|(name, description)| {
            Component::new(name.to_string(), description.to_string())
        })
}

/// Generate a random Relationship
fn arb_relationship() -> impl Strategy<Value = Relationship> {
    (
        "[A-Z][a-zA-Z]{1,20}",
        "[A-Z][a-zA-Z]{1,20}",
        "(depends|uses|contains)",
    )
        .prop_map(|(source, target, relationship_type)| {
            Relationship {
                source: source.to_string(),
                target: target.to_string(),
                relationship_type: relationship_type.to_string(),
            }
        })
}

/// Generate a random DesignDecision
fn arb_design_decision() -> impl Strategy<Value = DesignDecision> {
    (
        "[A-Z][a-zA-Z ]{1,30}",
        "[a-z ]{1,100}",
    )
        .prop_map(|(title, rationale)| {
            DesignDecision {
                title: title.to_string(),
                rationale: rationale.to_string(),
            }
        })
}

/// Generate a random ArchitectureInfo
fn arb_architecture_info() -> impl Strategy<Value = ArchitectureInfo> {
    "[a-z ]{1,50}"
        .prop_map(|design_description| {
            ArchitectureInfo::new(design_description.to_string())
        })
}

/// Generate a random ApiItemType
fn arb_api_item_type() -> impl Strategy<Value = ApiItemType> {
    prop_oneof![
        Just(ApiItemType::Function),
        Just(ApiItemType::Struct),
        Just(ApiItemType::Trait),
        Just(ApiItemType::Enum),
    ]
}

/// Generate a random ApiItem
fn arb_api_item() -> impl Strategy<Value = ApiItem> {
    (
        "[a-z_]{1,20}",
        arb_api_item_type(),
        "fn [a-z_]{1,20}\\(\\) -> Result<\\(\\)>",
    )
        .prop_map(|(name, item_type, signature)| {
            ApiItem::new(name.to_string(), item_type, signature.to_string())
        })
}

/// Generate a random ExtractedMetadata
fn arb_extracted_metadata() -> impl Strategy<Value = ExtractedMetadata> {
    Just(ExtractedMetadata::new())
        .prop_map(|_| {
            ExtractedMetadata::new()
        })
}

/// Generate a random GenerationReport
fn arb_generation_report() -> impl Strategy<Value = GenerationReport> {
    Just(GenerationReport::new())
        .prop_map(|_| {
            GenerationReport::new()
        })
}

// ============================================================================
// Property 1: Data model serialization round-trip
// ============================================================================
//
// For any valid data model, serializing to JSON and then deserializing
// should produce an equivalent value. This ensures that:
// 1. All fields are correctly serialized
// 2. All fields are correctly deserialized
// 3. No data is lost during the round-trip
// 4. The deserialized value equals the original value
//
// Test Strategy: Generate random data models, serialize to JSON, deserialize,
// and verify the result equals the original.

#[test]
fn property_code_example_serialization_roundtrip() {
    proptest!(|(example in arb_code_example())| {
        // Serialize to JSON
        let json = serde_json::to_string(&example)
            .expect("Failed to serialize CodeExample");

        // Deserialize from JSON
        let deserialized: CodeExample = serde_json::from_str(&json)
            .expect("Failed to deserialize CodeExample");

        // Verify all fields match
        prop_assert_eq!(example.title, deserialized.title);
        prop_assert_eq!(example.code, deserialized.code);
        prop_assert_eq!(example.language, deserialized.language);
        prop_assert_eq!(example.expected_output, deserialized.expected_output);
    });
}

#[test]
fn property_parameter_serialization_roundtrip() {
    proptest!(|(param in arb_parameter())| {
        // Serialize to JSON
        let json = serde_json::to_string(&param)
            .expect("Failed to serialize Parameter");

        // Deserialize from JSON
        let deserialized: Parameter = serde_json::from_str(&json)
            .expect("Failed to deserialize Parameter");

        // Verify all fields match
        prop_assert_eq!(param.name, deserialized.name);
        prop_assert_eq!(param.param_type, deserialized.param_type);
        prop_assert_eq!(param.description, deserialized.description);
        prop_assert_eq!(param.required, deserialized.required);
    });
}

#[test]
fn property_command_option_serialization_roundtrip() {
    proptest!(|(option in arb_command_option())| {
        // Serialize to JSON
        let json = serde_json::to_string(&option)
            .expect("Failed to serialize CommandOption");

        // Deserialize from JSON
        let deserialized: CommandOption = serde_json::from_str(&json)
            .expect("Failed to deserialize CommandOption");

        // Verify all fields match
        prop_assert_eq!(option.name, deserialized.name);
        prop_assert_eq!(option.short_flag, deserialized.short_flag);
        prop_assert_eq!(option.long_flag, deserialized.long_flag);
        prop_assert_eq!(option.description, deserialized.description);
        prop_assert_eq!(option.value_type, deserialized.value_type);
        prop_assert_eq!(option.required, deserialized.required);
        prop_assert_eq!(option.default_value, deserialized.default_value);
    });
}

#[test]
fn property_readme_info_serialization_roundtrip() {
    proptest!(|(readme in arb_readme_info())| {
        // Serialize to JSON
        let json = serde_json::to_string(&readme)
            .expect("Failed to serialize ReadmeInfo");

        // Deserialize from JSON
        let deserialized: ReadmeInfo = serde_json::from_str(&json)
            .expect("Failed to deserialize ReadmeInfo");

        // Verify all fields match
        prop_assert_eq!(readme.project_name, deserialized.project_name);
        prop_assert_eq!(readme.description, deserialized.description);
        prop_assert_eq!(readme.features, deserialized.features);
        prop_assert_eq!(readme.installation_steps, deserialized.installation_steps);
        prop_assert_eq!(readme.examples, deserialized.examples);
    });
}

#[test]
fn property_cli_command_serialization_roundtrip() {
    proptest!(|(cmd in arb_cli_command())| {
        // Serialize to JSON
        let json = serde_json::to_string(&cmd)
            .expect("Failed to serialize CliCommand");

        // Deserialize from JSON
        let deserialized: CliCommand = serde_json::from_str(&json)
            .expect("Failed to deserialize CliCommand");

        // Verify all fields match
        prop_assert_eq!(cmd.name, deserialized.name);
        prop_assert_eq!(cmd.description, deserialized.description);
        prop_assert_eq!(cmd.purpose, deserialized.purpose);
        prop_assert_eq!(cmd.options, deserialized.options);
        prop_assert_eq!(cmd.examples, deserialized.examples);
        prop_assert_eq!(cmd.category, deserialized.category);
    });
}

#[test]
fn property_component_serialization_roundtrip() {
    proptest!(|(component in arb_component())| {
        // Serialize to JSON
        let json = serde_json::to_string(&component)
            .expect("Failed to serialize Component");

        // Deserialize from JSON
        let deserialized: Component = serde_json::from_str(&json)
            .expect("Failed to deserialize Component");

        // Verify all fields match
        prop_assert_eq!(component.name, deserialized.name);
        prop_assert_eq!(component.description, deserialized.description);
        prop_assert_eq!(component.responsibility, deserialized.responsibility);
        prop_assert_eq!(component.dependencies, deserialized.dependencies);
        prop_assert_eq!(component.public_interfaces, deserialized.public_interfaces);
    });
}

#[test]
fn property_relationship_serialization_roundtrip() {
    proptest!(|(rel in arb_relationship())| {
        // Serialize to JSON
        let json = serde_json::to_string(&rel)
            .expect("Failed to serialize Relationship");

        // Deserialize from JSON
        let deserialized: Relationship = serde_json::from_str(&json)
            .expect("Failed to deserialize Relationship");

        // Verify all fields match
        prop_assert_eq!(rel.source, deserialized.source);
        prop_assert_eq!(rel.target, deserialized.target);
        prop_assert_eq!(rel.relationship_type, deserialized.relationship_type);
    });
}

#[test]
fn property_design_decision_serialization_roundtrip() {
    proptest!(|(decision in arb_design_decision())| {
        // Serialize to JSON
        let json = serde_json::to_string(&decision)
            .expect("Failed to serialize DesignDecision");

        // Deserialize from JSON
        let deserialized: DesignDecision = serde_json::from_str(&json)
            .expect("Failed to deserialize DesignDecision");

        // Verify all fields match
        prop_assert_eq!(decision.title, deserialized.title);
        prop_assert_eq!(decision.rationale, deserialized.rationale);
    });
}

#[test]
fn property_architecture_info_serialization_roundtrip() {
    proptest!(|(arch in arb_architecture_info())| {
        // Serialize to JSON
        let json = serde_json::to_string(&arch)
            .expect("Failed to serialize ArchitectureInfo");

        // Deserialize from JSON
        let deserialized: ArchitectureInfo = serde_json::from_str(&json)
            .expect("Failed to deserialize ArchitectureInfo");

        // Verify all fields match
        prop_assert_eq!(arch.design_description, deserialized.design_description);
        prop_assert_eq!(arch.components, deserialized.components);
        prop_assert_eq!(arch.relationships, deserialized.relationships);
        prop_assert_eq!(arch.design_decisions, deserialized.design_decisions);
    });
}

#[test]
fn property_api_item_serialization_roundtrip() {
    proptest!(|(item in arb_api_item())| {
        // Serialize to JSON
        let json = serde_json::to_string(&item)
            .expect("Failed to serialize ApiItem");

        // Deserialize from JSON
        let deserialized: ApiItem = serde_json::from_str(&json)
            .expect("Failed to deserialize ApiItem");

        // Verify all fields match
        prop_assert_eq!(item.name, deserialized.name);
        prop_assert_eq!(item.item_type, deserialized.item_type);
        prop_assert_eq!(item.description, deserialized.description);
        prop_assert_eq!(item.signature, deserialized.signature);
        prop_assert_eq!(item.parameters, deserialized.parameters);
        prop_assert_eq!(item.return_type, deserialized.return_type);
        prop_assert_eq!(item.examples, deserialized.examples);
    });
}

#[test]
fn property_extracted_metadata_serialization_roundtrip() {
    proptest!(|(metadata in arb_extracted_metadata())| {
        // Serialize to JSON
        let json = serde_json::to_string(&metadata)
            .expect("Failed to serialize ExtractedMetadata");

        // Deserialize from JSON
        let deserialized: ExtractedMetadata = serde_json::from_str(&json)
            .expect("Failed to deserialize ExtractedMetadata");

        // Verify all fields match
        prop_assert_eq!(metadata.readme_info, deserialized.readme_info);
        prop_assert_eq!(metadata.cli_commands, deserialized.cli_commands);
        prop_assert_eq!(metadata.architecture_info, deserialized.architecture_info);
        prop_assert_eq!(metadata.api_items, deserialized.api_items);
    });
}

#[test]
fn property_generation_report_serialization_roundtrip() {
    proptest!(|(report in arb_generation_report())| {
        // Serialize to JSON
        let json = serde_json::to_string(&report)
            .expect("Failed to serialize GenerationReport");

        // Deserialize from JSON
        let deserialized: GenerationReport = serde_json::from_str(&json)
            .expect("Failed to deserialize GenerationReport");

        // Verify all fields match
        prop_assert_eq!(report.generated_files, deserialized.generated_files);
        prop_assert_eq!(report.warnings, deserialized.warnings);
        prop_assert_eq!(report.errors, deserialized.errors);
    });
}

// ============================================================================
// Additional round-trip tests with YAML serialization
// ============================================================================

#[test]
fn property_readme_info_yaml_serialization_roundtrip() {
    proptest!(|(readme in arb_readme_info())| {
        // Serialize to YAML
        let yaml = serde_yaml::to_string(&readme)
            .expect("Failed to serialize ReadmeInfo to YAML");

        // Deserialize from YAML
        let deserialized: ReadmeInfo = serde_yaml::from_str(&yaml)
            .expect("Failed to deserialize ReadmeInfo from YAML");

        // Verify all fields match
        prop_assert_eq!(readme.project_name, deserialized.project_name);
        prop_assert_eq!(readme.description, deserialized.description);
    });
}

#[test]
fn property_cli_command_yaml_serialization_roundtrip() {
    proptest!(|(cmd in arb_cli_command())| {
        // Serialize to YAML
        let yaml = serde_yaml::to_string(&cmd)
            .expect("Failed to serialize CliCommand to YAML");

        // Deserialize from YAML
        let deserialized: CliCommand = serde_yaml::from_str(&yaml)
            .expect("Failed to deserialize CliCommand from YAML");

        // Verify all fields match
        prop_assert_eq!(cmd.name, deserialized.name);
        prop_assert_eq!(cmd.description, deserialized.description);
        prop_assert_eq!(cmd.category, deserialized.category);
    });
}

#[test]
fn property_architecture_info_yaml_serialization_roundtrip() {
    proptest!(|(arch in arb_architecture_info())| {
        // Serialize to YAML
        let yaml = serde_yaml::to_string(&arch)
            .expect("Failed to serialize ArchitectureInfo to YAML");

        // Deserialize from YAML
        let deserialized: ArchitectureInfo = serde_yaml::from_str(&yaml)
            .expect("Failed to deserialize ArchitectureInfo from YAML");

        // Verify all fields match
        prop_assert_eq!(arch.design_description, deserialized.design_description);
    });
}

#[test]
fn property_api_item_yaml_serialization_roundtrip() {
    proptest!(|(item in arb_api_item())| {
        // Serialize to YAML
        let yaml = serde_yaml::to_string(&item)
            .expect("Failed to serialize ApiItem to YAML");

        // Deserialize from YAML
        let deserialized: ApiItem = serde_yaml::from_str(&yaml)
            .expect("Failed to deserialize ApiItem from YAML");

        // Verify all fields match
        prop_assert_eq!(item.name, deserialized.name);
        prop_assert_eq!(item.item_type, deserialized.item_type);
        prop_assert_eq!(item.signature, deserialized.signature);
    });
}
