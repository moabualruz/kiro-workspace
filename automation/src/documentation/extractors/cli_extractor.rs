//! CLI command metadata extraction
//!
//! Extracts CLI command definitions from source code for CLI reference generation.
//! Implements Requirements F27-2.1, F27-2.2, F27-2.3

use crate::documentation::{CliCommand, CodeExample, CommandOption, Result, DocumentationError};
use std::path::Path;
use std::fs;
use regex::Regex;

/// Extracts CLI command metadata from source code
pub struct CliCommandExtractor;

impl CliCommandExtractor {
    /// Create a new CLI command extractor
    pub fn new() -> Self {
        Self
    }

    /// Parse CLI command definitions from parser.rs
    ///
    /// # Arguments
    ///
    /// * `parser_path` - Path to the CLI parser file
    ///
    /// # Returns
    ///
    /// Vector of CLI commands
    fn parse_parser_file(&self, parser_path: &Path) -> Result<Vec<CliCommand>> {
        if !parser_path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(parser_path)
            .map_err(|e| DocumentationError::IoError(e))?;

        let mut commands = Vec::new();

        // Extract command definitions from doc comments and struct definitions
        let lines: Vec<&str> = content.lines().collect();
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i];

            // Look for command struct definitions
            if line.contains("struct") && line.contains("Command") {
                let cmd_name = self.extract_command_name(line);
                if !cmd_name.is_empty() {
                    let mut cmd = CliCommand::new(
                        cmd_name.clone(),
                        format!("Command: {}", cmd_name),
                        "general".to_string(),
                    );

                    // Extract options from following lines
                    let mut j = i + 1;
                    while j < lines.len() && !lines[j].contains("}") {
                        if lines[j].contains("pub") && lines[j].contains(":") {
                            if let Some(option) = self.extract_option_from_line(lines[j]) {
                                cmd.options.push(option);
                            }
                        }
                        j += 1;
                    }

                    // Add default example
                    cmd.examples.push(CodeExample::new(
                        format!("Basic {} usage", cmd_name),
                        format!("wst {} --help", cmd_name.to_lowercase()),
                        "bash".to_string(),
                    ));

                    commands.push(cmd);
                }
            }

            i += 1;
        }

        Ok(commands)
    }

    /// Extract command name from struct definition
    fn extract_command_name(&self, line: &str) -> String {
        if let Some(start) = line.find("struct ") {
            let after_struct = &line[start + 7..];
            if let Some(end) = after_struct.find(|c: char| !c.is_alphanumeric() && c != '_') {
                return after_struct[..end].to_string();
            }
        }
        String::new()
    }

    /// Extract command option from line
    fn extract_option_from_line(&self, line: &str) -> Option<CommandOption> {
        // Look for patterns like: pub verbose: bool,
        let re = Regex::new(r"pub\s+(\w+)\s*:\s*(\w+)").ok()?;
        
        if let Some(caps) = re.captures(line) {
            let name = caps.get(1)?.as_str().to_string();
            let value_type = caps.get(2)?.as_str().to_string();

            let mut option = CommandOption::new(
                name.clone(),
                format!("--{}", name),
                format!("Option: {}", name),
            );
            option.value_type = value_type;

            Some(option)
        } else {
            None
        }
    }

    /// Extract commands from commands directory
    ///
    /// # Arguments
    ///
    /// * `commands_dir` - Path to the commands directory
    ///
    /// # Returns
    ///
    /// Vector of CLI commands
    fn extract_from_commands_dir(&self, commands_dir: &Path) -> Result<Vec<CliCommand>> {
        if !commands_dir.exists() {
            return Ok(Vec::new());
        }

        let mut commands = Vec::new();

        // Read all .rs files in commands directory
        for entry in fs::read_dir(commands_dir)
            .map_err(|e| DocumentationError::IoError(e))?
        {
            let entry = entry.map_err(|e| DocumentationError::IoError(e))?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "rs") {
                let content = fs::read_to_string(&path)
                    .map_err(|e| DocumentationError::IoError(e))?;

                // Extract command name from file name
                if let Some(file_name) = path.file_stem() {
                    if let Some(cmd_name) = file_name.to_str() {
                        if cmd_name != "mod" {
                            let mut cmd = CliCommand::new(
                                cmd_name.to_string(),
                                self.extract_description_from_content(&content),
                                "general".to_string(),
                            );

                            // Extract options from content
                            cmd.options = self.extract_options_from_content(&content);

                            // Add example
                            cmd.examples.push(CodeExample::new(
                                format!("{} example", cmd_name),
                                format!("wst {} --help", cmd_name),
                                "bash".to_string(),
                            ));

                            commands.push(cmd);
                        }
                    }
                }
            }
        }

        Ok(commands)
    }

    /// Extract description from file content
    fn extract_description_from_content(&self, content: &str) -> String {
        // Look for doc comments at the start
        for line in content.lines() {
            if line.trim().starts_with("///") {
                return line
                    .trim_start_matches("///")
                    .trim()
                    .to_string();
            }
        }
        "Command".to_string()
    }

    /// Extract options from file content
    fn extract_options_from_content(&self, content: &str) -> Vec<CommandOption> {
        let mut options = Vec::new();
        let re = Regex::new(r"#\[arg\(.*?long\s*=\s*[\"']([^\"']+)[\"']").ok();

        if let Some(re) = re {
            for caps in re.captures_iter(content) {
                if let Some(flag) = caps.get(1) {
                    let flag_str = flag.as_str();
                    let option = CommandOption::new(
                        flag_str.to_string(),
                        format!("--{}", flag_str),
                        format!("Option: {}", flag_str),
                    );
                    options.push(option);
                }
            }
        }

        options
    }

    /// Extract CLI commands from source code
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Vector of CLI commands
    pub fn extract(&self, source_dir: &Path) -> Result<Vec<CliCommand>> {
        let parser_path = source_dir.join("cli").join("parser.rs");
        let commands_dir = source_dir.join("commands");

        let mut commands = self.parse_parser_file(&parser_path)?;
        let mut commands_from_dir = self.extract_from_commands_dir(&commands_dir)?;

        commands.append(&mut commands_from_dir);

        // Remove duplicates by name
        commands.sort_by(|a, b| a.name.cmp(&b.name));
        commands.dedup_by(|a, b| a.name == b.name);

        Ok(commands)
    }
}

impl Default for CliCommandExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_extractor_creation() {
        let extractor = CliCommandExtractor::new();
        assert_eq!(std::mem::size_of_val(&extractor), 0); // Zero-sized type
    }

    #[test]
    fn test_extract_command_name() {
        let extractor = CliCommandExtractor::new();
        let name = extractor.extract_command_name("pub struct BuildCommand {");
        assert_eq!(name, "BuildCommand");
    }

    #[test]
    fn test_extract_command_name_with_generics() {
        let extractor = CliCommandExtractor::new();
        let name = extractor.extract_command_name("pub struct TestCommand<T> {");
        assert_eq!(name, "TestCommand");
    }

    #[test]
    fn test_extract_option_from_line() {
        let extractor = CliCommandExtractor::new();
        let option = extractor.extract_option_from_line("pub verbose: bool,");
        assert!(option.is_some());
        let opt = option.unwrap();
        assert_eq!(opt.name, "verbose");
        assert_eq!(opt.value_type, "bool");
    }

    #[test]
    fn test_extract_description_from_content() {
        let extractor = CliCommandExtractor::new();
        let content = "/// Build the project\npub fn build() {}";
        let desc = extractor.extract_description_from_content(content);
        assert_eq!(desc, "Build the project");
    }

    #[test]
    fn test_extract_description_no_doc_comment() {
        let extractor = CliCommandExtractor::new();
        let content = "pub fn build() {}";
        let desc = extractor.extract_description_from_content(content);
        assert_eq!(desc, "Command");
    }
}
