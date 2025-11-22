#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_all_tools() {
        let tools = get_all_tools();
        assert_eq!(tools.len(), 8);
        assert!(tools.iter().any(|t| t.name == "discover_projects"));
        assert!(tools.iter().any(|t| t.name == "scaffold"));
    }

    #[test]
    fn test_get_tool() {
        let tool = get_tool("scaffold");
        assert!(tool.is_some());
        assert_eq!(tool.unwrap().name, "scaffold");
    }

    #[test]
    fn test_tool_schemas_are_valid() {
        let tools = get_all_tools();
        for tool in tools {
            // Verify input_schema is an object
            assert!(
                tool.input_schema.is_object(),
                "Tool {} input_schema must be an object",
                tool.name
            );
            // Verify output_schema is an object
            assert!(
                tool.output_schema.is_object(),
                "Tool {} output_schema must be an object",
                tool.name
            );
        }
    }
}

