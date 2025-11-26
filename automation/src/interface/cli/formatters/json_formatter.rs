//! JSON output formatter.
//!
//! This module provides formatting for JSON output, suitable for automation and scripting.

use super::{OutputFormat, OutputFormatter};
use serde_json::{json, Value};

/// JSON output formatter
pub struct JsonFormatter;

impl OutputFormatter for JsonFormatter {
    fn format_success(&self, message: &str) -> String {
        let response = json!({
            "status": "success",
            "message": message
        });
        response.to_string()
    }

    fn format_error(&self, error: &str) -> String {
        let response = json!({
            "status": "error",
            "message": error
        });
        response.to_string()
    }

    fn format(&self) -> OutputFormat {
        OutputFormat::Json
    }
}

impl JsonFormatter {
    /// Create a new JSON formatter
    pub fn new() -> Self {
        Self
    }

    /// Format a response with data
    pub fn format_response(&self, status: &str, data: Value) -> String {
        let response = json!({
            "status": status,
            "data": data
        });
        response.to_string()
    }

    /// Format a list response
    pub fn format_list(&self, items: Vec<Value>) -> String {
        let response = json!({
            "status": "success",
            "data": {
                "items": items,
                "count": items.len()
            }
        });
        response.to_string()
    }

    /// Format a paginated response
    pub fn format_paginated(&self, items: Vec<Value>, page: usize, total: usize) -> String {
        let response = json!({
            "status": "success",
            "data": {
                "items": items,
                "pagination": {
                    "page": page,
                    "total": total
                }
            }
        });
        response.to_string()
    }
}

impl Default for JsonFormatter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_success() {
        let formatter = JsonFormatter::new();
        let result = formatter.format_success("Operation completed");
        let parsed: Value = serde_json::from_str(&result).unwrap();
        assert_eq!(parsed["status"], "success");
        assert_eq!(parsed["message"], "Operation completed");
    }

    #[test]
    fn test_format_error() {
        let formatter = JsonFormatter::new();
        let result = formatter.format_error("Something went wrong");
        let parsed: Value = serde_json::from_str(&result).unwrap();
        assert_eq!(parsed["status"], "error");
        assert_eq!(parsed["message"], "Something went wrong");
    }

    #[test]
    fn test_format_list() {
        let formatter = JsonFormatter::new();
        let items = vec![
            json!({"id": 1, "name": "Item 1"}),
            json!({"id": 2, "name": "Item 2"}),
        ];
        let result = formatter.format_list(items);
        let parsed: Value = serde_json::from_str(&result).unwrap();
        assert_eq!(parsed["status"], "success");
        assert_eq!(parsed["data"]["count"], 2);
    }
}
