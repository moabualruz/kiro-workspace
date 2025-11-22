/// Help Command Handler
///
/// Handles help display for commands and the general help system.
/// Implements REQ-F6-1-2.1, REQ-F6-1-2.2, REQ-F6-1-2.3

use crate::cli::CliIntegration;
use anyhow::Result;

/// Help command handler
pub struct HelpCommandHandler {
    integration: CliIntegration,
}

impl HelpCommandHandler {
    /// Create a new help command handler
    pub fn new() -> Self {
        HelpCommandHandler {
            integration: CliIntegration::new(),
        }
    }

    /// Handle help request for a specific command
    /// 
    /// Implements REQ-F6-1-2.1: Display comprehensive help information
    /// including command description, usage syntax, available options, and examples
    pub fn handle_command_help(&self, command: &str) -> Result<()> {
        self.integration.display_help(Some(command))
    }

    /// Handle general help request (no specific command)
    /// 
    /// Implements REQ-F6-1-1.1, REQ-F6-1-1.2: Display command list
    /// when no arguments provided
    pub fn handle_general_help(&self) -> Result<()> {
        self.integration.display_help(None)
    }

    /// Handle help for all commands in a category
    pub fn handle_category_help(&self, category: &str) -> Result<()> {
        let commands = self.integration.registry().list_by_category(category);
        
        if commands.is_empty() {
            println!("No commands found in category: {}", category);
            return Ok(());
        }

        println!("Commands in category: {}\n", category);
        for cmd in commands {
            println!("  {:<20} {}", cmd.name, cmd.description);
        }

        Ok(())
    }

    /// Display help for all available commands
    pub fn handle_all_commands_help(&self) -> Result<()> {
        let categories = self.integration.registry().get_categories();
        
        println!("Available Commands:\n");
        
        for category in categories {
            println!("{}:", category);
            let commands = self.integration.registry().list_by_category(&category);
            for cmd in commands {
                println!("  {:<20} {}", cmd.name, cmd.description);
            }
            println!();
        }

        Ok(())
    }
}

impl Default for HelpCommandHandler {
    fn default() -> Self {
        Self::new()
    }
}
