use crate::core::error::CoreError;
use crate::infrastructure::workflow::context::{ContextApplier, ContextType, WorkflowContext};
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

