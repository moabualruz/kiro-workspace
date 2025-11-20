/// Completion Command Handler
///
/// Handles shell completion script generation and installation instructions.
/// Implements REQ-F6-1-4.1, REQ-F6-1-4.2, REQ-F6-1-4.3

use crate::cli::{CliIntegration, Shell};
use anyhow::Result;

/// Completion command handler
pub struct CompletionCommandHandler {
    integration: CliIntegration,
}

impl CompletionCommandHandler {
    /// Create a new completion command handler
    pub fn new() -> Self {
        CompletionCommandHandler {
            integration: CliIntegration::new(),
        }
    }

    /// Generate completion script for a shell
    /// 
    /// Implements REQ-F6-1-4.1, REQ-F6-1-4.2: Generate valid completion scripts
    /// for bash, zsh, and fish shells
    pub fn generate_completion(&self, shell: Shell) -> Result<()> {
        let script = self.integration.generate_completion_script(shell);
        println!("{}", script);
        Ok(())
    }

    /// Display installation instructions for a shell
    /// 
    /// Implements REQ-F6-1-4.3: Provide shell-specific completion instructions
    pub fn show_installation_instructions(&self, shell: Shell) -> Result<()> {
        let instructions = self.integration.get_completion_instructions(shell);
        println!("{}", instructions);
        Ok(())
    }

    /// Handle completion request from shell
    /// 
    /// Implements REQ-F6-1-4.1, REQ-F6-1-4.2: Handle shell completion requests
    /// and generate appropriate completions
    pub fn handle_completion_request(
        &self,
        shell: Shell,
        current_word: String,
        previous_words: Vec<String>,
    ) -> Result<()> {
        use crate::cli::CompletionRequest;

        let request = CompletionRequest::new(shell, current_word, previous_words);
        let response = self.integration.completion_generator().handle_completion(request);

        // Output completions in shell-appropriate format
        for completion in &response.completions {
            if let Some(description) = response.descriptions.get(completion) {
                // For shells that support descriptions
                match shell {
                    Shell::Zsh | Shell::Fish => {
                        println!("{}\t{}", completion, description);
                    }
                    Shell::Bash => {
                        println!("{}", completion);
                    }
                }
            } else {
                println!("{}", completion);
            }
        }

        Ok(())
    }

    /// Install completion for a shell
    /// 
    /// Implements REQ-F6-1-4.3: Provide installation process
    pub fn install_completion(&self, shell: Shell) -> Result<()> {
        println!("Installing {} completion for wst...\n", shell.as_str());
        
        // Show instructions
        self.show_installation_instructions(shell)?;
        
        println!("\nTo complete installation, run the commands above and reload your shell.");
        Ok(())
    }

    /// List supported shells
    pub fn list_supported_shells(&self) -> Result<()> {
        println!("Supported shells for completion:");
        println!("  bash  - Bash shell");
        println!("  zsh   - Zsh shell");
        println!("  fish  - Fish shell");
        Ok(())
    }
}

impl Default for CompletionCommandHandler {
    fn default() -> Self {
        Self::new()
    }
}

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
