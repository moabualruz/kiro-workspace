//! Input Prompt Engine
//!
//! Handles displaying prompts and collecting user input for interactive workflows.

use super::errors::PromptError;
use super::models::{InputPrompt, InputType};

/// Trait for rendering and collecting input prompts
pub trait InputPromptEngine {
    /// Prompt for input with the given prompt definition
    fn prompt_for_input(&self, prompt: &InputPrompt) -> Result<String, PromptError>;

    /// Display a prompt without collecting input
    fn display_prompt(&self, prompt: &InputPrompt) -> Result<(), PromptError>;

    /// Read input from the user
    fn read_input(&self) -> Result<String, PromptError>;
}

/// Renders prompts for display in the terminal
pub struct PromptRenderer {
    /// Whether to use colored output
    use_colors: bool,
    /// Whether to use compact format
    compact_mode: bool,
}

impl PromptRenderer {
    /// Create a new prompt renderer
    pub fn new() -> Self {
        PromptRenderer {
            use_colors: true,
            compact_mode: false,
        }
    }

    /// Create a new prompt renderer with custom settings
    pub fn with_settings(use_colors: bool, compact_mode: bool) -> Self {
        PromptRenderer {
            use_colors,
            compact_mode,
        }
    }

    /// Render a prompt for display
    pub fn render(&self, prompt: &InputPrompt) -> String {
        if self.compact_mode {
            self.render_compact(prompt)
        } else {
            self.render_full(prompt)
        }
    }

    /// Render a prompt in full format with all details
    fn render_full(&self, prompt: &InputPrompt) -> String {
        let mut output = String::new();

        // Add blank line before prompt
        output.push('\n');

        // Add field name and description
        output.push_str(&format!("{}: {}\n", prompt.field_name, prompt.description));

        // Add format information
        output.push_str(&format!("Format: {}\n", prompt.format));

        // Add optional indicator and default value
        if prompt.is_optional {
            output.push_str("(Optional");
            if let Some(ref default) = prompt.default_value {
                output.push_str(&format!(", default: {})", default));
            } else {
                output.push_str(")");
            }
            output.push('\n');
        }

        // Add help text if available
        if let Some(ref help) = prompt.help_text {
            output.push_str(&format!("Help: {}\n", help));
        }

        // Add input prompt
        output.push_str("> ");
        output
    }

    /// Render a prompt in compact format
    fn render_compact(&self, prompt: &InputPrompt) -> String {
        let mut output = String::new();

        // Compact format: field_name (format) [optional]: 
        output.push_str(&prompt.field_name);
        output.push_str(" (");
        output.push_str(&prompt.format);
        output.push(')');

        if prompt.is_optional {
            output.push_str(" [optional");
            if let Some(ref default) = prompt.default_value {
                output.push_str(&format!(", default: {}", default));
            }
            output.push(']');
        }

        output.push_str(": ");
        output
    }

    /// Display field name with description
    pub fn display_field_info(&self, field_name: &str, description: &str) -> String {
        format!("{}: {}", field_name, description)
    }

    /// Display format information
    pub fn display_format(&self, format: &str) -> String {
        format!("Format: {}", format)
    }

    /// Display optional indicator with default value
    pub fn display_optional_info(&self, default_value: Option<&str>) -> String {
        match default_value {
            Some(default) => format!("(Optional, default: {})", default),
            None => "(Optional)".to_string(),
        }
    }

    /// Display help text
    pub fn display_help(&self, help_text: &str) -> String {
        format!("Help: {}", help_text)
    }
}

impl Default for PromptRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Reads user input from stdin
pub struct InputReader {
    /// Maximum number of lines to read for multiline input
    max_lines: Option<usize>,
    /// Whether to allow multiline input
    allow_multiline: bool,
}

impl InputReader {
    /// Create a new input reader
    pub fn new() -> Self {
        InputReader {
            max_lines: None,
            allow_multiline: false,
        }
    }

    /// Create a new input reader with multiline support
    pub fn with_multiline(max_lines: Option<usize>) -> Self {
        InputReader {
            max_lines,
            allow_multiline: true,
        }
    }

    /// Read a single line of input from stdin
    pub fn read_line(&self) -> Result<String, PromptError> {
        use std::io::BufRead;

        let stdin = std::io::stdin();
        let mut line = String::new();

        stdin
            .lock()
            .read_line(&mut line)
            .map_err(|e| PromptError::InputReadFailed(e.to_string()))?;

        // Remove trailing newline
        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }

        Ok(line)
    }

    /// Read multiple lines of input from stdin
    pub fn read_multiline(&self) -> Result<String, PromptError> {
        use std::io::BufRead;

        let stdin = std::io::stdin();
        let mut lines = Vec::new();
        let mut line_count = 0;

        loop {
            let mut line = String::new();
            stdin
                .lock()
                .read_line(&mut line)
                .map_err(|e| PromptError::InputReadFailed(e.to_string()))?;

            // Check for EOF
            if line.is_empty() {
                break;
            }

            // Check for max lines limit
            if let Some(max) = self.max_lines {
                if line_count >= max {
                    break;
                }
            }

            // Remove trailing newline for display but keep for joining
            if line.ends_with('\n') {
                line.pop();
                if line.ends_with('\r') {
                    line.pop();
                }
            }

            // Empty line signals end of multiline input
            if line.is_empty() && line_count > 0 {
                break;
            }

            lines.push(line);
            line_count += 1;
        }

        Ok(lines.join("\n"))
    }

    /// Read input of a specific type
    pub fn read_input_type(&self, input_type: &InputType) -> Result<String, PromptError> {
        match input_type {
            InputType::Choice(_) => self.read_line(),
            InputType::Text => {
                if self.allow_multiline {
                    self.read_multiline()
                } else {
                    self.read_line()
                }
            }
            _ => self.read_line(),
        }
    }
}

impl Default for InputReader {
    fn default() -> Self {
        Self::new()
    }
}

/// Default implementation of InputPromptEngine
pub struct DefaultPromptEngine {
    renderer: PromptRenderer,
    reader: InputReader,
}

impl DefaultPromptEngine {
    /// Create a new default prompt engine
    pub fn new() -> Self {
        DefaultPromptEngine {
            renderer: PromptRenderer::new(),
            reader: InputReader::new(),
        }
    }

    /// Create a new default prompt engine with custom renderer settings
    pub fn with_renderer_settings(use_colors: bool, compact_mode: bool) -> Self {
        DefaultPromptEngine {
            renderer: PromptRenderer::with_settings(use_colors, compact_mode),
            reader: InputReader::new(),
        }
    }

    /// Create a new default prompt engine with multiline support
    pub fn with_multiline_support(max_lines: Option<usize>) -> Self {
        DefaultPromptEngine {
            renderer: PromptRenderer::new(),
            reader: InputReader::with_multiline(max_lines),
        }
    }

    /// Get the input type name for display
    fn get_input_type_name(input_type: &InputType) -> &'static str {
        match input_type {
            InputType::Text => "text",
            InputType::Number => "number",
            InputType::Path => "path",
            InputType::Choice(_) => "choice",
            InputType::Email => "email",
            InputType::Url => "url",
        }
    }

    /// Convert input string to the appropriate type
    fn convert_input_type(input: &str, input_type: &InputType) -> Result<String, PromptError> {
        match input_type {
            InputType::Text => Ok(input.to_string()),
            InputType::Number => {
                // Validate that input can be parsed as a number
                input
                    .parse::<f64>()
                    .map_err(|_| {
                        PromptError::InvalidConfiguration(format!(
                            "Input '{}' is not a valid number",
                            input
                        ))
                    })?;
                Ok(input.to_string())
            }
            InputType::Path => {
                // Path validation - just ensure it's not empty
                if input.is_empty() {
                    Err(PromptError::InvalidConfiguration(
                        "Path cannot be empty".to_string(),
                    ))
                } else {
                    Ok(input.to_string())
                }
            }
            InputType::Choice(choices) => {
                // Validate that input is in the list of choices
                if choices.contains(&input.to_string()) {
                    Ok(input.to_string())
                } else {
                    Err(PromptError::InvalidConfiguration(format!(
                        "Input '{}' is not a valid choice",
                        input
                    )))
                }
            }
            InputType::Email => {
                // Basic email validation
                if input.contains('@') && input.contains('.') {
                    Ok(input.to_string())
                } else {
                    Err(PromptError::InvalidConfiguration(
                        "Input is not a valid email address".to_string(),
                    ))
                }
            }
            InputType::Url => {
                // Basic URL validation
                if input.starts_with("http://") || input.starts_with("https://") {
                    Ok(input.to_string())
                } else {
                    Err(PromptError::InvalidConfiguration(
                        "Input is not a valid URL (must start with http:// or https://)".to_string(),
                    ))
                }
            }
        }
    }
}

impl Default for DefaultPromptEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl InputPromptEngine for DefaultPromptEngine {
    fn prompt_for_input(&self, prompt: &InputPrompt) -> Result<String, PromptError> {
        self.display_prompt(prompt)?;
        let input = self.read_input()?;

        // If input is empty and there's a default, use the default
        if input.is_empty() {
            if let Some(ref default) = prompt.default_value {
                return Ok(default.clone());
            }
        }

        // Convert input to the appropriate type
        Self::convert_input_type(&input, &prompt.validation_rules.input_type)?;

        Ok(input)
    }

    fn display_prompt(&self, prompt: &InputPrompt) -> Result<(), PromptError> {
        let formatted = self.renderer.render(prompt);
        print!("{}", formatted);

        // Flush stdout to ensure prompt is displayed immediately
        use std::io::Write;
        std::io::stdout()
            .flush()
            .map_err(|e| PromptError::DisplayFailed(e.to_string()))?;

        Ok(())
    }

    fn read_input(&self) -> Result<String, PromptError> {
        self.reader.read_line()
    }
}
