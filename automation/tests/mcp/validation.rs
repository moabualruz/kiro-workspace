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

