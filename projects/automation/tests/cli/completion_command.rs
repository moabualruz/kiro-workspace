#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_completion_command_handler_creation() {
        let _handler = CompletionCommandHandler::new();
        assert!(true);
    }

    #[test]
    fn test_generate_completion_bash() {
        let handler = CompletionCommandHandler::new();
        let result = handler.generate_completion(Shell::Bash);
        assert!(result.is_ok());
    }

    #[test]
    fn test_generate_completion_zsh() {
        let handler = CompletionCommandHandler::new();
        let result = handler.generate_completion(Shell::Zsh);
        assert!(result.is_ok());
    }

    #[test]
    fn test_generate_completion_fish() {
        let handler = CompletionCommandHandler::new();
        let result = handler.generate_completion(Shell::Fish);
        assert!(result.is_ok());
    }

    #[test]
    fn test_show_installation_instructions_bash() {
        let handler = CompletionCommandHandler::new();
        let result = handler.show_installation_instructions(Shell::Bash);
        assert!(result.is_ok());
    }

    #[test]
    fn test_show_installation_instructions_zsh() {
        let handler = CompletionCommandHandler::new();
        let result = handler.show_installation_instructions(Shell::Zsh);
        assert!(result.is_ok());
    }

    #[test]
    fn test_show_installation_instructions_fish() {
        let handler = CompletionCommandHandler::new();
        let result = handler.show_installation_instructions(Shell::Fish);
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_completion_request() {
        let handler = CompletionCommandHandler::new();
        let result = handler.handle_completion_request(
            Shell::Bash,
            "pro".to_string(),
            vec!["wst".to_string()],
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_install_completion() {
        let handler = CompletionCommandHandler::new();
        let result = handler.install_completion(Shell::Bash);
        assert!(result.is_ok());
    }

    #[test]
    fn test_list_supported_shells() {
        let handler = CompletionCommandHandler::new();
        let result = handler.list_supported_shells();
        assert!(result.is_ok());
    }
}

