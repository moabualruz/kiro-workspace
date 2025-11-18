use crate::core::error::CoreError;
use crate::workflow::context::{ContextItem, ContextLoader, ContextMetadata, ContextType};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// File system-based context loader
pub struct FileSystemContextLoader {
    workspace_root: PathBuf,
}

impl FileSystemContextLoader {
    /// Create a new file system context loader
    pub fn new(workspace_root: PathBuf) -> Self {
        Self { workspace_root }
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
        let content = fs::read_to_string(path).map_err(|e| CoreError::Io(e))?;

        let metadata = fs::metadata(path).map_err(|e| CoreError::Io(e))?;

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
        let entries = fs::read_dir(dir).map_err(|e| CoreError::Io(e))?;

        for entry in entries {
            let entry = entry.map_err(|e| CoreError::Io(e))?;
            let path = entry.path();

            if path.is_file() {
                match self.load_file(&path) {
                    Ok(item) => items.push(item),
                    Err(e) => {
                        eprintln!("Warning: Failed to load context file {:?}: {}", path, e);
                    }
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
                }
                Ok(_) => {
                    // No items for this type, skip
                }
                Err(e) => {
                    eprintln!(
                        "Warning: Failed to load context type {:?}: {}",
                        context_type, e
                    );
                }
            }
        }

        Ok(all_context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_context_loader_creation() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        assert_eq!(loader.workspace_root, temp_dir.path());
    }

    #[test]
    fn test_get_context_dir() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let context_dir = loader.get_context_dir("project-1");
        assert!(context_dir.ends_with("project-1/context"));
    }

    #[test]
    fn test_get_type_dir() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());

        let business_dir = loader.get_type_dir("project-1", &ContextType::Business);
        assert!(business_dir.ends_with("project-1/context/business"));

        let domain_dir = loader.get_type_dir("project-1", &ContextType::Domain);
        assert!(domain_dir.ends_with("project-1/context/domain"));
    }

    #[test]
    fn test_load_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let items = loader
            .load_context("project-1", &ContextType::Business)
            .unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn test_load_file() {
        let temp_dir = TempDir::new().unwrap();
        let context_dir = temp_dir
            .path()
            .join(".kiro/specs/project-1/context/business");
        fs::create_dir_all(&context_dir).unwrap();

        let file_path = context_dir.join("requirements.md");
        fs::write(&file_path, "# Business Requirements\n\nSome requirements").unwrap();

        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let items = loader
            .load_context("project-1", &ContextType::Business)
            .unwrap();

        assert_eq!(items.len(), 1);
        assert!(items[0].content.contains("Business Requirements"));
    }

    #[test]
    fn test_load_all_context() {
        let temp_dir = TempDir::new().unwrap();

        // Create business context
        let business_dir = temp_dir
            .path()
            .join(".kiro/specs/project-1/context/business");
        fs::create_dir_all(&business_dir).unwrap();
        fs::write(
            business_dir.join("requirements.md"),
            "Business requirements",
        )
        .unwrap();

        // Create domain context
        let domain_dir = temp_dir.path().join(".kiro/specs/project-1/context/domain");
        fs::create_dir_all(&domain_dir).unwrap();
        fs::write(domain_dir.join("glossary.md"), "Domain glossary").unwrap();

        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let all_context = loader.load_all_context("project-1").unwrap();

        assert_eq!(all_context.len(), 2);
        assert!(all_context.contains_key(&ContextType::Business));
        assert!(all_context.contains_key(&ContextType::Domain));
    }
}
