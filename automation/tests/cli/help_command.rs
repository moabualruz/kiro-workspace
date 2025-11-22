#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_help_command_handler_creation() {
        let _handler = HelpCommandHandler::new();
        assert!(true);
    }

    #[test]
    fn test_handle_command_help() {
        let handler = HelpCommandHandler::new();
        let result = handler.handle_command_help("project create");
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_command_help_unknown() {
        let handler = HelpCommandHandler::new();
        let result = handler.handle_command_help("unknown");
        assert!(result.is_err());
    }

    #[test]
    fn test_handle_general_help() {
        let handler = HelpCommandHandler::new();
        let result = handler.handle_general_help();
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_category_help() {
        let handler = HelpCommandHandler::new();
        let result = handler.handle_category_help("Project");
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_category_help_empty() {
        let handler = HelpCommandHandler::new();
        let result = handler.handle_category_help("NonExistent");
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_all_commands_help() {
        let handler = HelpCommandHandler::new();
        let result = handler.handle_all_commands_help();
        assert!(result.is_ok());
    }
}

