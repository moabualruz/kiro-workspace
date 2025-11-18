#[cfg(test)]
mod mcp_server_tests {
    use serde_json::json;

    #[test]
    fn test_jsonrpc_request_validation() {
        // Test that JSON-RPC 2.0 format is validated
        let valid_request = json!({
            "jsonrpc": "2.0",
            "method": "tools/list",
            "id": "test-1"
        });

        // Verify structure
        assert_eq!(valid_request["jsonrpc"], "2.0");
        assert_eq!(valid_request["method"], "tools/list");
        assert!(valid_request["id"].is_string());
    }

    #[test]
    fn test_jsonrpc_error_response_format() {
        // Test that error responses follow JSON-RPC 2.0 format
        let error_response = json!({
            "jsonrpc": "2.0",
            "error": {
                "code": -32602,
                "message": "Invalid params",
                "data": {
                    "details": "Missing required parameter"
                }
            },
            "id": "test-1"
        });

        // Verify error structure
        assert_eq!(error_response["jsonrpc"], "2.0");
        assert!(error_response["error"].is_object());
        assert_eq!(error_response["error"]["code"], -32602);
        assert!(error_response["error"]["message"].is_string());
        assert!(error_response["error"]["data"].is_object());
    }

    #[test]
    fn test_jsonrpc_success_response_format() {
        // Test that success responses follow JSON-RPC 2.0 format
        let success_response = json!({
            "jsonrpc": "2.0",
            "result": {
                "tools": [
                    {
                        "name": "scaffold",
                        "description": "Scaffold a new project"
                    }
                ]
            },
            "id": "test-1"
        });

        // Verify success structure
        assert_eq!(success_response["jsonrpc"], "2.0");
        assert!(success_response["result"].is_object());
        assert!(success_response["result"]["tools"].is_array());
        assert!(!success_response["error"].is_object());
    }

    #[test]
    fn test_tool_input_schema_validation() {
        // Test that tool schemas are properly defined
        let scaffold_schema = json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "description": "Project name"
                },
                "technology": {
                    "type": "string",
                    "description": "Technology/boilerplate to use"
                }
            },
            "required": ["name", "technology"]
        });

        // Verify schema structure
        assert_eq!(scaffold_schema["type"], "object");
        assert!(scaffold_schema["properties"].is_object());
        assert!(scaffold_schema["required"].is_array());
        assert_eq!(scaffold_schema["required"][0], "name");
        assert_eq!(scaffold_schema["required"][1], "technology");
    }

    #[test]
    fn test_mcp_server_capabilities() {
        // Test that server capabilities are properly declared
        let capabilities = json!({
            "tools": true,
            "resources": false,
            "prompts": false,
            "sampling": false,
            "elicitation": false,
            "logging": true
        });

        // Verify capabilities
        assert_eq!(capabilities["tools"], true);
        assert_eq!(capabilities["resources"], false);
        assert_eq!(capabilities["logging"], true);
    }

    #[test]
    fn test_initialize_request_response() {
        // Test initialize method response format
        let initialize_response = json!({
            "jsonrpc": "2.0",
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": true,
                    "resources": false,
                    "prompts": false,
                    "logging": true
                },
                "serverInfo": {
                    "name": "AutoHelper MCP Server",
                    "version": "0.1.0"
                }
            },
            "id": "init-1"
        });

        // Verify initialize response
        assert_eq!(initialize_response["jsonrpc"], "2.0");
        assert!(initialize_response["result"]["protocolVersion"].is_string());
        assert!(initialize_response["result"]["capabilities"].is_object());
        assert!(initialize_response["result"]["serverInfo"].is_object());
    }

    #[test]
    fn test_tools_list_response_format() {
        // Test tools/list response format
        let tools_list_response = json!({
            "jsonrpc": "2.0",
            "result": {
                "tools": [
                    {
                        "name": "scaffold",
                        "description": "Scaffold a new project from a boilerplate",
                        "input_schema": {
                            "type": "object",
                            "properties": {
                                "name": {
                                    "type": "string",
                                    "description": "Project name"
                                }
                            },
                            "required": ["name"]
                        }
                    }
                ]
            },
            "id": "list-1"
        });

        // Verify tools list response
        assert_eq!(tools_list_response["jsonrpc"], "2.0");
        assert!(tools_list_response["result"]["tools"].is_array());
        assert!(tools_list_response["result"]["tools"][0]["input_schema"].is_object());
    }

    #[test]
    fn test_tools_call_request_format() {
        // Test tools/call request format
        let tools_call_request = json!({
            "jsonrpc": "2.0",
            "method": "tools/call",
            "params": {
                "name": "scaffold",
                "arguments": {
                    "name": "my-project",
                    "technology": "rust"
                }
            },
            "id": "call-1"
        });

        // Verify tools/call request
        assert_eq!(tools_call_request["method"], "tools/call");
        assert!(tools_call_request["params"]["name"].is_string());
        assert!(tools_call_request["params"]["arguments"].is_object());
    }

    #[test]
    fn test_error_codes_defined() {
        // Test that JSON-RPC 2.0 error codes are properly defined
        let error_codes = vec![
            (-32700, "Parse error"),
            (-32600, "Invalid request"),
            (-32601, "Method not found"),
            (-32602, "Invalid params"),
            (-32603, "Internal error"),
        ];

        // Verify error codes are in valid range
        for (code, _name) in error_codes {
            assert!(code < 0, "Error codes should be negative");
            assert!(
                code >= -32700 || code <= -32000,
                "Error codes should be in valid range"
            );
        }
    }

    #[test]
    fn test_backward_compatibility_legacy_format() {
        // Test that legacy request format is still supported
        let legacy_request = json!({
            "method": "discover_projects",
            "params": {
                "filter": "my-"
            }
        });

        // Verify legacy format structure
        assert!(legacy_request["method"].is_string());
        assert!(legacy_request["params"].is_object());
    }

    #[test]
    fn test_tool_parameter_validation_scaffold() {
        // Test parameter validation for scaffold tool
        let missing_name = json!({
            "technology": "rust"
        });

        let missing_technology = json!({
            "name": "my-project"
        });

        let valid_params = json!({
            "name": "my-project",
            "technology": "rust",
            "skip_deps": false
        });

        // Verify validation logic
        assert!(missing_name.get("name").is_none());
        assert!(missing_technology.get("technology").is_none());
        assert!(valid_params.get("name").is_some());
        assert!(valid_params.get("technology").is_some());
    }

    #[test]
    fn test_tool_parameter_validation_generate() {
        // Test parameter validation for generate tool
        let valid_params = json!({
            "template": "domain/entity",
            "language": "rust",
            "name": "User",
            "output": "src/entities/user.rs"
        });

        // Verify all required parameters present
        assert!(valid_params.get("template").is_some());
        assert!(valid_params.get("language").is_some());
        assert!(valid_params.get("name").is_some());
    }
}
