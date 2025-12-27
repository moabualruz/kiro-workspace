//! Format module - Main code formatting interface and event handling
//!
//! Translated from: packages/opencode/src/format/index.ts

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::Mutex;

// use crate::bus::Bus;
// use crate::file::File;
// use crate::util::log::Log;
// use crate::config::config::Config;
// use crate::project::instance::Instance;

use super::formatter;

/// Formatter status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatterStatus {
    pub name: String,
    pub extensions: Vec<String>,
    pub enabled: bool,
}

/// Format state containing enabled formatters and their status
struct FormatState {
    enabled: HashMap<String, bool>,
    formatters: HashMap<String, formatter::FormatterInfo>,
}

/// Format namespace - manages code formatting operations
pub mod format {
    use super::*;

    // const LOG: Log = Log::create("format");

    /// Global format state
    static FORMAT_STATE: Mutex<Option<Arc<FormatState>>> = Mutex::new(None);

    /// Initialize format state
    pub async fn init_state() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut state_guard = FORMAT_STATE.lock().await;
        if state_guard.is_some() {
            return Ok(());
        }

        let mut enabled = HashMap::new();
        // let cfg = Config::get().await?;

        let mut formatters = HashMap::new();

        // if cfg.formatter != Some(false) {
        // Add built-in formatters
        for formatter_info in formatter::all_formatters() {
            formatters.insert(formatter_info.name.clone(), formatter_info);
        }

        // Apply config overrides would go here
        // for (name, config_override) in cfg.formatter.iter() { ... }
        // }

        let state = FormatState {
            enabled,
            formatters,
        };

        *state_guard = Some(Arc::new(state));
        Ok(())
    }

    /// Check if a formatter is enabled
    pub async fn is_formatter_enabled(formatter_name: &str) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        init_state().await?;
        let state_guard = FORMAT_STATE.lock().await;
        if let Some(state) = state_guard.as_ref() {
            if let Some(&enabled) = state.enabled.get(formatter_name) {
                return Ok(enabled);
            }

            // Check if formatter exists and is enabled
            if let Some(formatter_info) = state.formatters.get(formatter_name) {
                let enabled = formatter::is_enabled(formatter_info).await;
                // Cache the result
                drop(state_guard);
                let mut state_guard = FORMAT_STATE.lock().await;
                if let Some(state) = state_guard.as_mut() {
                    state.enabled.insert(formatter_name.to_string(), enabled);
                }
                return Ok(enabled);
            }
        }

        Ok(false)
    }

    /// Get formatters for a file extension
    pub async fn get_formatters_for_extension(ext: &str) -> Result<Vec<formatter::FormatterInfo>, Box<dyn std::error::Error + Send + Sync>> {
        init_state().await?;
        let state_guard = FORMAT_STATE.lock().await;
        let mut result = Vec::new();

        if let Some(state) = state_guard.as_ref() {
            for formatter_info in state.formatters.values() {
                if formatter_info.extensions.contains(&ext.to_string()) {
                    if is_formatter_enabled(&formatter_info.name).await? {
                        result.push(formatter_info.clone());
                    }
                }
            }
        }

        Ok(result)
    }

    /// Get status of all formatters
    pub async fn status() -> Result<Vec<FormatterStatus>, Box<dyn std::error::Error + Send + Sync>> {
        init_state().await?;
        let state_guard = FORMAT_STATE.lock().await;
        let mut result = Vec::new();

        if let Some(state) = state_guard.as_ref() {
            for formatter_info in state.formatters.values() {
                let enabled = is_formatter_enabled(&formatter_info.name).await?;
                result.push(FormatterStatus {
                    name: formatter_info.name.clone(),
                    extensions: formatter_info.extensions.clone(),
                    enabled,
                });
            }
        }

        Ok(result)
    }

    /// Initialize the format system and set up event handlers
    pub async fn init() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        init_state().await?;
        // log.info("init");

        // Set up file edit event handler
        // Bus::subscribe(File::event_edited(), |payload: serde_json::Value| {
        //     if let Some(file) = payload.get("properties").and_then(|p| p.get("file")).and_then(|f| f.as_str()) {
        //         let rt = tokio::runtime::Runtime::new().unwrap();
        //         rt.block_on(async {
        //             format_file(file).await;
        //         });
        //     }
        // });

        Ok(())
    }

    /// Format a file using appropriate formatters
    pub async fn format_file(file_path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // log.info("formatting", { file: file_path });

        let ext = std::path::Path::new(file_path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let formatters = get_formatters_for_extension(ext).await?;

        for formatter_info in formatters {
            // log.info("running", { command: formatter_info.command });

            let command = formatter_info.command.iter()
                .map(|arg| arg.replace("$FILE", file_path))
                .collect::<Vec<String>>();

            if command.is_empty() {
                continue;
            }

            let mut cmd = Command::new(&command[0]);
            cmd.args(&command[1..]);

            // Set environment variables
            for (key, value) in &formatter_info.environment {
                cmd.env(key, value);
            }

            // Set working directory
            // cmd.current_dir(Instance::directory().await?);

            match cmd.output() {
                Ok(output) => {
                    if !output.status.success() {
                        // log.error("failed", {
                        //     command: formatter_info.command,
                        //     environment: formatter_info.environment,
                        //     exit_code: output.status.code(),
                        // });
                    }
                }
                Err(e) => {
                    // log.error("failed to format file", {
                    //     error: e,
                    //     command: formatter_info.command,
                    //     environment: formatter_info.environment,
                    //     file: file_path,
                    // });
                }
            }
        }

        Ok(())
    }
}

// Re-export main types and functions
pub use format::*;