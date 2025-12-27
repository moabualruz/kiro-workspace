use crate::config::markdown::ConfigMarkdown;
use crate::config::config::Config;
use crate::mcp::MCP;
use crate::provider::provider::Provider;
use crate::cli::ui::UI;

pub fn format_error(error: &Box<dyn std::error::Error + Send + Sync>) -> String {
    // Check for MCP.Failed errors
    if let Some(mcp_error) = error.downcast_ref::<MCPFailed>() {
        return format!("MCP server \"{}\" failed. Note, opencode does not support MCP authentication yet.", mcp_error.name);
    }

    // Check for Provider.ModelNotFoundError
    if let Some(model_error) = error.downcast_ref::<ModelNotFoundError>() {
        let mut lines = vec![format!("Model not found: {}/{}", model_error.provider_id, model_error.model_id)];

        if !model_error.suggestions.is_empty() {
            lines.push(format!("Did you mean: {}", model_error.suggestions.join(", ")));
        }

        lines.push("Try: `opencode models` to list available models".to_string());
        lines.push("Or check your config (opencode.json) provider/model names".to_string());

        return lines.join("\n");
    }

    // Check for Provider.InitError
    if let Some(init_error) = error.downcast_ref::<ProviderInitError>() {
        return format!("Failed to initialize provider \"{}\". Check credentials and configuration.", init_error.provider_id);
    }

    // Check for Config.JsonError
    if let Some(json_error) = error.downcast_ref::<ConfigJsonError>() {
        let mut msg = format!("Config file at {} is not valid JSON(C)", json_error.path);
        if let Some(error_msg) = &json_error.message {
            msg.push_str(&format!(": {}", error_msg));
        }
        return msg;
    }

    // Check for Config.ConfigDirectoryTypoError
    if let Some(typo_error) = error.downcast_ref::<ConfigDirectoryTypoError>() {
        return format!("Directory \"{}\" in {} is not valid. Rename the directory to \"{}\" or remove it. This is a common typo.",
            typo_error.dir, typo_error.path, typo_error.suggestion);
    }

    // Check for ConfigMarkdown.FrontmatterError
    if let Some(frontmatter_error) = error.downcast_ref::<FrontmatterError>() {
        return format!("Failed to parse frontmatter in {}:\n{}", frontmatter_error.path, frontmatter_error.message);
    }

    // Check for Config.InvalidError
    if let Some(invalid_error) = error.downcast_ref::<ConfigInvalidError>() {
        let mut lines = vec![format!("Configuration is invalid{}",
            if invalid_error.path != "config" && !invalid_error.path.is_empty() {
                format!(" at {}", invalid_error.path)
            } else {
                String::new()
            })];

        if let Some(msg) = &invalid_error.message {
            lines[0].push_str(&format!(": {}", msg));
        }

        for issue in &invalid_error.issues {
            lines.push(format!("↳ {} {}", issue.message, issue.path.join(".")));
        }

        return lines.join("\n");
    }

    // Check for UI.CancelledError
    if error.downcast_ref::<CancelledError>().is_some() {
        return String::new();
    }

    String::new()
}

pub fn format_unknown_error(error: &Box<dyn std::error::Error + Send + Sync>) -> String {
    // Try to format as a standard error
    let error_string = error.to_string();

    // If it's a standard error with backtrace, include it
    if let Some(backtrace) = error.backtrace() {
        format!("{}\n{:?}", error_string, backtrace)
    } else {
        error_string
    }
}

// Error type definitions (simplified - would need proper implementations)
#[derive(Debug)]
pub struct MCPFailed {
    pub name: String,
}

#[derive(Debug)]
pub struct ModelNotFoundError {
    pub provider_id: String,
    pub model_id: String,
    pub suggestions: Vec<String>,
}

#[derive(Debug)]
pub struct ProviderInitError {
    pub provider_id: String,
}

#[derive(Debug)]
pub struct ConfigJsonError {
    pub path: String,
    pub message: Option<String>,
}

#[derive(Debug)]
pub struct ConfigDirectoryTypoError {
    pub dir: String,
    pub path: String,
    pub suggestion: String,
}

#[derive(Debug)]
pub struct FrontmatterError {
    pub path: String,
    pub message: String,
}

#[derive(Debug)]
pub struct ConfigIssue {
    pub message: String,
    pub path: Vec<String>,
}

#[derive(Debug)]
pub struct ConfigInvalidError {
    pub path: String,
    pub message: Option<String>,
    pub issues: Vec<ConfigIssue>,
}

#[derive(Debug)]
pub struct CancelledError;
