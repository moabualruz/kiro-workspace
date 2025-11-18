use anyhow::{anyhow, Result};
use serde_json::Value;

/// Validates parameters against a JSON Schema
pub fn validate_parameters(params: &Value, schema: &Value) -> Result<()> {
    // If params is null and schema allows it, that's valid
    if params.is_null() {
        if schema.get("type").and_then(|v| v.as_str()) == Some("object") {
            params_to_object(params)?;
        }
        return Ok(());
    }

    // Params must be an object
    if !params.is_object() {
        return Err(anyhow!(
            "Parameters must be a JSON object, got {}",
            params.type_str()
        ));
    }

    // Get schema properties and required fields
    let properties = schema
        .get("properties")
        .and_then(|v| v.as_object())
        .ok_or_else(|| anyhow!("Schema must define properties"))?;

    let required = schema
        .get("required")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let params_obj = params.as_object().unwrap();

    // Check required fields
    for req_field in &required {
        if !params_obj.contains_key(*req_field) {
            return Err(anyhow!(
                "Missing required parameter '{}'. Required parameters: {}",
                req_field,
                required.join(", ")
            ));
        }
    }

    // Validate each parameter
    for (key, value) in params_obj {
        if let Some(prop_schema) = properties.get(key) {
            validate_parameter_value(key, value, prop_schema)?;
        } else if schema.get("additionalProperties").and_then(|v| v.as_bool()) == Some(false) {
            return Err(anyhow!(
                "Unknown parameter '{}'. Allowed parameters: {}",
                key,
                properties.keys().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    }

    Ok(())
}

/// Validates a single parameter value against its schema
fn validate_parameter_value(name: &str, value: &Value, schema: &Value) -> Result<()> {
    let expected_type = schema.get("type").and_then(|v| v.as_str());

    match expected_type {
        Some("string") => {
            if !value.is_string() {
                return Err(anyhow!(
                    "Parameter '{}' must be a string, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("boolean") => {
            if !value.is_boolean() {
                return Err(anyhow!(
                    "Parameter '{}' must be a boolean, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("integer") => {
            if !value.is_i64() {
                return Err(anyhow!(
                    "Parameter '{}' must be an integer, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("number") => {
            if !value.is_number() {
                return Err(anyhow!(
                    "Parameter '{}' must be a number, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("array") => {
            if !value.is_array() {
                return Err(anyhow!(
                    "Parameter '{}' must be an array, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("object") => {
            if !value.is_object() {
                return Err(anyhow!(
                    "Parameter '{}' must be an object, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        _ => {}
    }

    Ok(())
}

/// Validates response against a JSON Schema
pub fn validate_response(response: &Value, schema: &Value) -> Result<()> {
    // Response must be an object
    if !response.is_object() {
        return Err(anyhow!(
            "Response must be a JSON object, got {}",
            response.type_str()
        ));
    }

    // Get schema properties and required fields
    let properties = schema
        .get("properties")
        .and_then(|v| v.as_object())
        .ok_or_else(|| anyhow!("Schema must define properties"))?;

    let required = schema
        .get("required")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let response_obj = response.as_object().unwrap();

    // Check required fields
    for req_field in &required {
        if !response_obj.contains_key(*req_field) {
            return Err(anyhow!(
                "Response missing required field '{}'. Required fields: {}",
                req_field,
                required.join(", ")
            ));
        }
    }

    // Validate each field
    for (key, value) in response_obj {
        if let Some(prop_schema) = properties.get(key) {
            validate_response_field(key, value, prop_schema)?;
        }
    }

    Ok(())
}

/// Validates a single response field against its schema
fn validate_response_field(name: &str, value: &Value, schema: &Value) -> Result<()> {
    let expected_type = schema.get("type").and_then(|v| v.as_str());

    match expected_type {
        Some("string") => {
            if !value.is_string() {
                return Err(anyhow!(
                    "Response field '{}' must be a string, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("boolean") => {
            if !value.is_boolean() {
                return Err(anyhow!(
                    "Response field '{}' must be a boolean, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("integer") => {
            if !value.is_i64() {
                return Err(anyhow!(
                    "Response field '{}' must be an integer, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("number") => {
            if !value.is_number() {
                return Err(anyhow!(
                    "Response field '{}' must be a number, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("array") => {
            if !value.is_array() {
                return Err(anyhow!(
                    "Response field '{}' must be an array, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        Some("object") => {
            if !value.is_object() {
                return Err(anyhow!(
                    "Response field '{}' must be an object, got {}",
                    name,
                    value.type_str()
                ));
            }
        }
        _ => {}
    }

    Ok(())
}

/// Helper trait to get type name as string
trait ValueTypeStr {
    fn type_str(&self) -> &'static str;
}

impl ValueTypeStr for Value {
    fn type_str(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::Number(_) => "number",
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        }
    }
}

/// Helper function to convert null to empty object
fn params_to_object(params: &Value) -> Result<()> {
    if params.is_null() {
        return Ok(());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_validate_parameters_valid() {
        let params = json!({
            "name": "test",
            "technology": "nestjs"
        });
        let schema = json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "technology": { "type": "string" }
            },
            "required": ["name", "technology"]
        });

        assert!(validate_parameters(&params, &schema).is_ok());
    }

    #[test]
    fn test_validate_parameters_missing_required() {
        let params = json!({
            "name": "test"
        });
        let schema = json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "technology": { "type": "string" }
            },
            "required": ["name", "technology"]
        });

        assert!(validate_parameters(&params, &schema).is_err());
    }

    #[test]
    fn test_validate_parameters_wrong_type() {
        let params = json!({
            "name": 123,
            "technology": "nestjs"
        });
        let schema = json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "technology": { "type": "string" }
            },
            "required": ["name", "technology"]
        });

        assert!(validate_parameters(&params, &schema).is_err());
    }

    #[test]
    fn test_validate_parameters_additional_properties_not_allowed() {
        let params = json!({
            "name": "test",
            "technology": "nestjs",
            "extra": "field"
        });
        let schema = json!({
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "technology": { "type": "string" }
            },
            "required": ["name", "technology"],
            "additionalProperties": false
        });

        assert!(validate_parameters(&params, &schema).is_err());
    }

    #[test]
    fn test_validate_response_valid() {
        let response = json!({
            "success": true,
            "message": "Test passed"
        });
        let schema = json!({
            "type": "object",
            "properties": {
                "success": { "type": "boolean" },
                "message": { "type": "string" }
            },
            "required": ["success", "message"]
        });

        assert!(validate_response(&response, &schema).is_ok());
    }

    #[test]
    fn test_validate_response_missing_required() {
        let response = json!({
            "success": true
        });
        let schema = json!({
            "type": "object",
            "properties": {
                "success": { "type": "boolean" },
                "message": { "type": "string" }
            },
            "required": ["success", "message"]
        });

        assert!(validate_response(&response, &schema).is_err());
    }
}
