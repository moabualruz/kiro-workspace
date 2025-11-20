/// Error Command Handler
///
/// Handles error formatting and display for CLI operations.
/// Implements REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3

use crate::cli::{CliIntegration, CliErrorType};

/// Error command handler
pub struct ErrorCommandHandler {
    integration: CliIntegration,
}

impl ErrorCommandHandler {
    /// Create a new error command handler
    pub fn new() -> Self {
        ErrorCommandHandler {
            integration: CliIntegration::new(),
        }
    }

    /// Handle invalid argument error
    /// 
    /// Implements REQ-F6-1-3.1: Display error message that identifies
    /// the specific problem and suggests correct usage
    pub fn handle_invalid_argument(&self, arg: &str, reason: &str, command: Option<&str>) {
        let error = CliErrorType::InvalidArgument {
            arg: arg.to_string(),
            reason: reason.to_string(),
        };
        self.integration.display_error(error, command);
    }

    /// Handle missing required options error
    /// 
    /// Implements REQ-F6-1-3.3: List which required options are missing
    pub fn handle_missing_required(&self, options: Vec<String>, command: Option<&str>) {
        let error = CliErrorType::MissingRequired { options };
        self.integration.display_error(error, command);
    }

    /// Handle unknown command error
    /// 
    /// Implements REQ-F6-1-3.2: Include reference to help command
    pub fn handle_unknown_command(&self, command: &str) {
        let error = CliErrorType::UnknownCommand {
            command: command.to_string(),
        };
        self.integration.display_error(error, None);
    }

    /// Handle invalid option value error
    pub fn handle_invalid_option_value(
        &self,
        option: &str,
        value: &str,
        expected: &str,
        command: Option<&str>,
    ) {
        let error = CliErrorType::InvalidOptionValue {
            option: option.to_string(),
            value: value.to_string(),
            expected: expected.to_string(),
        };
        self.integration.display_error(error, command);
    }

    /// Handle missing value error
    pub fn handle_missing_value(&self, option: &str, command: Option<&str>) {
        let error = CliErrorType::MissingValue {
            option: option.to_string(),
        };
        self.integration.display_error(error, command);
    }

    /// Validate command and report errors
    /// 
    /// Implements REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3: Catch parsing
    /// and validation errors, format and display them with help references
    pub fn validate_and_report(&self, command: &str, provided_options: &[&str]) -> bool {
        match self.integration.validate_command(command, provided_options) {
            Ok(()) => true,
            Err(missing) => {
                self.handle_missing_required(missing, Some(command));
                false
            }
        }
    }

    /// Validate option value and report errors
    pub fn validate_option_and_report(
        &self,
        command: &str,
        option: &str,
        value: &str,
    ) -> bool {
        match self.integration.validate_option_value(command, option, value) {
            Ok(()) => true,
            Err(reason) => {
                self.handle_invalid_option_value(option, value, &reason, Some(command));
                false
            }
        }
    }
}

impl Default for ErrorCommandHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_command_handler_creation() {
        let _handler = ErrorCommandHandler::new();
        assert!(true);
    }

    #[test]
    fn test_handle_invalid_argument() {
        let handler = ErrorCommandHandler::new();
        // Just verify it doesn't panic
        handler.handle_invalid_argument("--invalid", "not recognized", Some("build"));
        assert!(true);
    }

    #[test]
    fn test_handle_missing_required() {
        let handler = ErrorCommandHandler::new();
        let options = vec!["--target".to_string(), "--output".to_string()];
        handler.handle_missing_required(options, Some("build"));
        assert!(true);
    }

    #[test]
    fn test_handle_unknown_command() {
        let handler = ErrorCommandHandler::new();
        handler.handle_unknown_command("unknown");
        assert!(true);
    }

    #[test]
    fn test_handle_invalid_option_value() {
        let handler = ErrorCommandHandler::new();
        handler.handle_invalid_option_value("--count", "abc", "integer", Some("process"));
        assert!(true);
    }

    #[test]
    fn test_handle_missing_value() {
        let handler = ErrorCommandHandler::new();
        handler.handle_missing_value("--output", Some("generate"));
        assert!(true);
    }

    #[test]
    fn test_validate_and_report_valid() {
        let handler = ErrorCommandHandler::new();
        let result = handler.validate_and_report("project create", &["name"]);
        assert!(result);
    }

    #[test]
    fn test_validate_option_and_report_valid() {
        let handler = ErrorCommandHandler::new();
        let result = handler.validate_option_and_report("project create", "name", "my-api");
        assert!(result);
    }

    #[test]
    fn test_validate_option_and_report_invalid_choice() {
        let handler = ErrorCommandHandler::new();
        let result = handler.validate_option_and_report("project create", "architecture", "invalid");
        assert!(!result);
    }
}
