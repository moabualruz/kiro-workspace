//! Format module - Code formatting utilities and formatter definitions
//!
//! Translated from: packages/opencode/src/format/formatter.ts

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

// use crate::project::instance::Instance;
// use crate::util::filesystem::Filesystem;
// use crate::flag::flag::Flag;

/// Formatter information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatterInfo {
    pub name: String,
    pub command: Vec<String>,
    #[serde(default)]
    pub environment: HashMap<String, String>,
    pub extensions: Vec<String>,
}

/// Formatter namespace - defines various code formatters
pub mod formatter {
    use super::*;

    /// Go formatter
    pub fn gofmt() -> FormatterInfo {
        FormatterInfo {
            name: "gofmt".to_string(),
            command: vec!["gofmt".to_string(), "-w".to_string(), "$FILE".to_string()],
            environment: HashMap::new(),
            extensions: vec![".go".to_string()],
        }
    }

    /// Elixir Mix formatter
    pub fn mix() -> FormatterInfo {
        FormatterInfo {
            name: "mix".to_string(),
            command: vec!["mix".to_string(), "format".to_string(), "$FILE".to_string()],
            environment: HashMap::new(),
            extensions: vec![
                ".ex".to_string(),
                ".exs".to_string(),
                ".eex".to_string(),
                ".heex".to_string(),
                ".leex".to_string(),
                ".neex".to_string(),
                ".sface".to_string(),
            ],
        }
    }

    /// Prettier formatter
    pub fn prettier() -> FormatterInfo {
        FormatterInfo {
            name: "prettier".to_string(),
            command: vec![
                "bun".to_string(), // Would use BunProc.which()
                "x".to_string(),
                "prettier".to_string(),
                "--write".to_string(),
                "$FILE".to_string(),
            ],
            environment: [("BUN_BE_BUN".to_string(), "1".to_string())].into_iter().collect(),
            extensions: vec![
                ".js".to_string(),
                ".jsx".to_string(),
                ".mjs".to_string(),
                ".cjs".to_string(),
                ".ts".to_string(),
                ".tsx".to_string(),
                ".mts".to_string(),
                ".cts".to_string(),
                ".html".to_string(),
                ".htm".to_string(),
                ".css".to_string(),
                ".scss".to_string(),
                ".sass".to_string(),
                ".less".to_string(),
                ".vue".to_string(),
                ".svelte".to_string(),
                ".json".to_string(),
                ".jsonc".to_string(),
                ".yaml".to_string(),
                ".yml".to_string(),
                ".toml".to_string(),
                ".xml".to_string(),
                ".md".to_string(),
                ".mdx".to_string(),
                ".graphql".to_string(),
                ".gql".to_string(),
            ],
        }
    }

    /// Biome formatter
    pub fn biome() -> FormatterInfo {
        FormatterInfo {
            name: "biome".to_string(),
            command: vec![
                "bun".to_string(), // Would use BunProc.which()
                "x".to_string(),
                "@biomejs/biome".to_string(),
                "format".to_string(),
                "--write".to_string(),
                "$FILE".to_string(),
            ],
            environment: [("BUN_BE_BUN".to_string(), "1".to_string())].into_iter().collect(),
            extensions: vec![
                ".js".to_string(),
                ".jsx".to_string(),
                ".mjs".to_string(),
                ".cjs".to_string(),
                ".ts".to_string(),
                ".tsx".to_string(),
                ".mts".to_string(),
                ".cts".to_string(),
                ".html".to_string(),
                ".htm".to_string(),
                ".css".to_string(),
                ".scss".to_string(),
                ".sass".to_string(),
                ".less".to_string(),
                ".vue".to_string(),
                ".svelte".to_string(),
                ".json".to_string(),
                ".jsonc".to_string(),
                ".yaml".to_string(),
                ".yml".to_string(),
                ".toml".to_string(),
                ".xml".to_string(),
                ".md".to_string(),
                ".mdx".to_string(),
                ".graphql".to_string(),
                ".gql".to_string(),
            ],
        }
    }

    /// Zig formatter
    pub fn zig() -> FormatterInfo {
        FormatterInfo {
            name: "zig".to_string(),
            command: vec!["zig".to_string(), "fmt".to_string(), "$FILE".to_string()],
            environment: HashMap::new(),
            extensions: vec![".zig".to_string(), ".zon".to_string()],
        }
    }

    /// Clang formatter
    pub fn clang() -> FormatterInfo {
        FormatterInfo {
            name: "clang-format".to_string(),
            command: vec!["clang-format".to_string(), "-i".to_string(), "$FILE".to_string()],
            environment: HashMap::new(),
            extensions: vec![
                ".c".to_string(),
                ".cc".to_string(),
                ".cpp".to_string(),
                ".cxx".to_string(),
                ".c++".to_string(),
                ".h".to_string(),
                ".hh".to_string(),
                ".hpp".to_string(),
                ".hxx".to_string(),
                ".h++".to_string(),
                ".ino".to_string(),
                ".C".to_string(),
                ".H".to_string(),
            ],
        }
    }

    /// Ruff formatter
    pub fn ruff() -> FormatterInfo {
        FormatterInfo {
            name: "ruff".to_string(),
            command: vec!["ruff".to_string(), "format".to_string(), "$FILE".to_string()],
            environment: HashMap::new(),
            extensions: vec![".py".to_string(), ".pyi".to_string()],
        }
    }

    /// Dart formatter
    pub fn dart() -> FormatterInfo {
        FormatterInfo {
            name: "dart".to_string(),
            command: vec!["dart".to_string(), "format".to_string(), "$FILE".to_string()],
            environment: HashMap::new(),
            extensions: vec![".dart".to_string()],
        }
    }

    /// Terraform formatter
    pub fn terraform() -> FormatterInfo {
        FormatterInfo {
            name: "terraform".to_string(),
            command: vec!["terraform".to_string(), "fmt".to_string(), "$FILE".to_string()],
            environment: HashMap::new(),
            extensions: vec![".tf".to_string(), ".tfvars".to_string()],
        }
    }

    /// Get all available formatters
    pub fn all_formatters() -> Vec<FormatterInfo> {
        vec![
            gofmt(),
            mix(),
            prettier(),
            biome(),
            zig(),
            clang(),
            ruff(),
            dart(),
            terraform(),
        ]
    }

    /// Check if a formatter is enabled for the current project
    pub async fn is_enabled(formatter: &FormatterInfo) -> bool {
        match formatter.name.as_str() {
            "gofmt" | "mix" | "zig" | "dart" | "terraform" => {
                // Check if command exists
                which(&formatter.command[0]).is_some()
            }
            "prettier" => {
                // Check for prettier in package.json
                check_package_json_for_dependency("prettier").await
            }
            "biome" => {
                // Check for biome config files
                check_for_config_files(&["biome.json", "biome.jsonc"]).await
            }
            "clang-format" => {
                // Check for .clang-format config
                check_for_config_files(&[".clang-format"]).await
            }
            "ruff" => {
                // Check for ruff availability and config
                if which("ruff").is_none() {
                    false
                } else {
                    check_for_config_files(&["pyproject.toml", "ruff.toml", ".ruff.toml"]).await
                }
            }
            _ => false,
        }
    }

    /// Check if a command exists in PATH
    fn which(command: &str) -> Option<String> {
        // Simplified - would use actual which functionality
        Some(command.to_string())
    }

    /// Check for dependency in package.json files
    async fn check_package_json_for_dependency(dep: &str) -> bool {
        // Simplified - would search for package.json files and check dependencies
        false
    }

    /// Check for existence of config files
    async fn check_for_config_files(files: &[&str]) -> bool {
        // Simplified - would search for config files in project
        false
    }
}

// Re-export main types and functions
pub use formatter::*;