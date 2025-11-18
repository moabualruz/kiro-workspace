use crate::core::error::CoreError;
use crate::workflow::context::{ContextApplier, ContextType, WorkflowContext};
use serde_json::{json, Value};

/// Default context applier implementation
pub struct DefaultContextApplier;

impl DefaultContextApplier {
    /// Create a new default context applier
    pub fn new() -> Self {
        Self
    }

    /// Extract key-value pairs from context content
    fn extract_key_values(&self, content: &str) -> Vec<(String, String)> {
        let mut pairs = Vec::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // Try to parse key: value format
            if let Some(colon_pos) = line.find(':') {
                let key = line[..colon_pos].trim().to_string();
                let value = line[colon_pos + 1..].trim().to_string();
                if !key.is_empty() && !value.is_empty() {
                    pairs.push((key, value));
                }
            }
        }

        pairs
    }

    /// Build context object from items
    fn build_context_object(&self, context: &WorkflowContext) -> Value {
        let mut context_obj = json!({});

        for (context_type, items) in &context.items {
            let type_name = match context_type {
                ContextType::Business => "business",
                ContextType::Domain => "domain",
                ContextType::Technical => "technical",
                ContextType::Compliance => "compliance",
                ContextType::Custom(name) => name.as_str(),
            };

            let mut type_items = Vec::new();
            for item in items {
                type_items.push(json!({
                    "file": item.metadata.file_path.to_string_lossy(),
                    "content": item.content,
                    "version": item.metadata.version,
                }));
            }

            context_obj[type_name] = json!(type_items);
        }

        context_obj
    }
}

impl Default for DefaultContextApplier {
    fn default() -> Self {
        Self::new()
    }
}

impl ContextApplier for DefaultContextApplier {
    fn apply_to_workflow(
        &self,
        context: &WorkflowContext,
        workflow_state: &mut Value,
    ) -> Result<(), CoreError> {
        // Add context to workflow state
        let context_obj = self.build_context_object(context);

        if let Some(state_obj) = workflow_state.as_object_mut() {
            state_obj.insert("context".to_string(), context_obj);
        }

        Ok(())
    }

    fn apply_to_generation(
        &self,
        context: &WorkflowContext,
        generation_config: &mut Value,
    ) -> Result<(), CoreError> {
        // Add context constraints to generation config
        let mut constraints = Vec::new();

        // Extract constraints from technical context
        if let Some(technical_items) = context.get_items(&ContextType::Technical) {
            for item in technical_items {
                let pairs = self.extract_key_values(&item.content);
                for (key, value) in pairs {
                    constraints.push(json!({
                        "type": "technical",
                        "key": key,
                        "value": value,
                    }));
                }
            }
        }

        // Extract constraints from compliance context
        if let Some(compliance_items) = context.get_items(&ContextType::Compliance) {
            for item in compliance_items {
                let pairs = self.extract_key_values(&item.content);
                for (key, value) in pairs {
                    constraints.push(json!({
                        "type": "compliance",
                        "key": key,
                        "value": value,
                    }));
                }
            }
        }

        if let Some(config_obj) = generation_config.as_object_mut() {
            config_obj.insert("context_constraints".to_string(), json!(constraints));
        }

        Ok(())
    }

    fn apply_constraints(
        &self,
        context: &WorkflowContext,
        constraints: &mut Vec<String>,
    ) -> Result<(), CoreError> {
        // Add context-based constraints

        // From technical context
        if let Some(technical_items) = context.get_items(&ContextType::Technical) {
            for item in technical_items {
                let pairs = self.extract_key_values(&item.content);
                for (key, value) in pairs {
                    constraints.push(format!("Technical constraint: {} = {}", key, value));
                }
            }
        }

        // From compliance context
        if let Some(compliance_items) = context.get_items(&ContextType::Compliance) {
            for item in compliance_items {
                let pairs = self.extract_key_values(&item.content);
                for (key, value) in pairs {
                    constraints.push(format!("Compliance constraint: {} = {}", key, value));
                }
            }
        }

        // From domain context
        if let Some(domain_items) = context.get_items(&ContextType::Domain) {
            for item in domain_items {
                if item.content.contains("glossary") || item.content.contains("Glossary") {
                    constraints
                        .push("Domain glossary must be respected in generated code".to_string());
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::context::{ContextItem, ContextMetadata};
    use chrono::Utc;
    use std::path::PathBuf;

    fn create_test_context() -> WorkflowContext {
        WorkflowContext::new("project-1".to_string(), "analysis".to_string())
    }

    fn create_test_item(content: &str, context_type: ContextType) -> ContextItem {
        ContextItem {
            metadata: ContextMetadata {
                context_type,
                file_path: PathBuf::from("test.md"),
                created_at: Utc::now(),
                last_modified: Utc::now(),
                source: "test".to_string(),
                version: "1.0.0".to_string(),
            },
            content: content.to_string(),
            parsed: None,
        }
    }

    #[test]
    fn test_applier_creation() {
        let applier = DefaultContextApplier::new();
        let _ = applier;
    }

    #[test]
    fn test_extract_key_values() {
        let applier = DefaultContextApplier::new();
        let content = "key1: value1\nkey2: value2\n# comment\n\nkey3: value3";
        let pairs = applier.extract_key_values(content);
        assert_eq!(pairs.len(), 3);
        assert_eq!(pairs[0], ("key1".to_string(), "value1".to_string()));
    }

    #[test]
    fn test_build_context_object() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item("Business requirements", ContextType::Business);
        context.add_item(ContextType::Business, item);

        let obj = applier.build_context_object(&context);
        assert!(obj.get("business").is_some());
    }

    #[test]
    fn test_apply_to_workflow() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item("Business requirements", ContextType::Business);
        context.add_item(ContextType::Business, item);

        let mut workflow_state = json!({});
        applier
            .apply_to_workflow(&context, &mut workflow_state)
            .unwrap();

        assert!(workflow_state.get("context").is_some());
    }

    #[test]
    fn test_apply_to_generation() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item(
            "performance: high\nsecurity: strict",
            ContextType::Technical,
        );
        context.add_item(ContextType::Technical, item);

        let mut generation_config = json!({});
        applier
            .apply_to_generation(&context, &mut generation_config)
            .unwrap();

        assert!(generation_config.get("context_constraints").is_some());
    }

    #[test]
    fn test_apply_constraints() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item("performance: high", ContextType::Technical);
        context.add_item(ContextType::Technical, item);

        let mut constraints = Vec::new();
        applier
            .apply_constraints(&context, &mut constraints)
            .unwrap();

        assert!(!constraints.is_empty());
        assert!(constraints[0].contains("Technical constraint"));
    }
}
