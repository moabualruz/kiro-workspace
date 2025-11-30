use crate::core::error::CoreError;
use crate::infrastructure::workflow::context::{
    ContextItem, ContextLoader, ContextMetadata, ContextType,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// File system-based context loader
pub struct FileSystemContextLoader {
    workspace_root: PathBuf,
}

impl FileSystemContextLoader {
    /// Create a new file system context loader
    pub fn new(workspace_root: &Path) -> Self {
        Self {
            workspace_root: workspace_root.to_path_buf(),
        }
    }

    /// Get context directory for a project
    fn get_context_dir(&self, project_id: &str) -> PathBuf {
        self.workspace_root
            .join(".kiro")
            .join("specs")
            .join(project_id)
            .join("context")
    }

    /// Get subdirectory for context type
    fn get_type_dir(&self, project_id: &str, context_type: &ContextType) -> PathBuf {
        let context_dir = self.get_context_dir(project_id);
        match context_type {
            ContextType::Business => context_dir.join("business"),
            ContextType::Domain => context_dir.join("domain"),
            ContextType::Technical => context_dir.join("technical"),
            ContextType::Compliance => context_dir.join("compliance"),
            ContextType::Custom(name) => context_dir.join(name),
        }
    }

    /// Load a single context file
    fn load_file(&self, path: &Path) -> Result<ContextItem, CoreError> {
        let content = fs::read_to_string(path).map_err(CoreError::Io)?;

        let metadata = fs::metadata(path).map_err(CoreError::Io)?;

        let created_at = metadata
            .created()
            .unwrap_or_else(|_| std::time::SystemTime::now())
            .into();
        let modified_at = metadata
            .modified()
            .unwrap_or_else(|_| std::time::SystemTime::now())
            .into();

        // Try to parse as JSON if it looks like JSON
        let parsed = if content.trim().starts_with('{') || content.trim().starts_with('[') {
            serde_json::from_str(&content).ok()
        } else {
            None
        };

        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(ContextItem {
            metadata: ContextMetadata {
                context_type: ContextType::Custom(file_name.clone()),
                file_path: path.to_path_buf(),
                created_at,
                last_modified: modified_at,
                source: "filesystem".to_string(),
                version: "1.0.0".to_string(),
            },
            content,
            parsed,
        })
    }

    /// Load all files from a directory
    fn load_directory(&self, dir: &Path) -> Result<Vec<ContextItem>, CoreError> {
        if !dir.exists() {
            return Ok(Vec::new());
        }

        let mut items = Vec::new();
        let entries = fs::read_dir(dir).map_err(CoreError::Io)?;

        for entry in entries {
            let entry = entry.map_err(CoreError::Io)?;
            let path = entry.path();

            if path.is_file() {
                match self.load_file(&path) {
                    Ok(item) => items.push(item),
                    Err(e) => {
                        eprintln!("Warning: Failed to load context file {:?}: {}", path, e);
                    },
                }
            }
        }

        Ok(items)
    }
}

impl ContextLoader for FileSystemContextLoader {
    fn load_context(
        &self,
        project_id: &str,
        context_type: &ContextType,
    ) -> Result<Vec<ContextItem>, CoreError> {
        let type_dir = self.get_type_dir(project_id, context_type);
        self.load_directory(&type_dir)
    }

    fn load_all_context(
        &self,
        project_id: &str,
    ) -> Result<HashMap<ContextType, Vec<ContextItem>>, CoreError> {
        let mut all_context = HashMap::new();

        // Load each context type
        let context_types = vec![
            ContextType::Business,
            ContextType::Domain,
            ContextType::Technical,
            ContextType::Compliance,
        ];

        for context_type in context_types {
            match self.load_context(project_id, &context_type) {
                Ok(items) if !items.is_empty() => {
                    all_context.insert(context_type, items);
                },
                Ok(_) => {
                    // No items for this type, skip
                },
                Err(e) => {
                    eprintln!(
                        "Warning: Failed to load context type {:?}: {}",
                        context_type, e
                    );
                },
            }
        }

        Ok(all_context)
    }
}
