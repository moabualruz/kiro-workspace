/// Utility functions for the workspace

/// Format a message
pub fn format_message(msg: &str) -> String {
    format!("[INFO] {}", msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_message() {
        let result = format_message("test");
        assert_eq!(result, "[INFO] test");
    }
}
