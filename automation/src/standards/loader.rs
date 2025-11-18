use super::cache::StandardsCache;
use super::fallback::FallbackProvider;
use super::parser::StandardsParser;
use super::types::{CodingStandards, FolderStructures, NamingConventions, TemplateConventions};
use anyhow::Result;
use std::path::{Path, PathBuf};

/// Loads and manages workspace standards dynamically
pub struct WorkspaceStandardsLoader {
    workspace_root: PathBuf,
    cache: StandardsCache,
}

impl WorkspaceStandardsLoader {
    /// Create a new standards loader
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            cache: StandardsCache::new(),
        }
    }

    /// Load naming conventions for a language
    pub fn load_naming_conventions(&self, language: &str) -> Result<NamingConventions> {
        // Check cache first
        if let Some(conventions) = self.cache.get_naming(language) {
            return Ok(conventions);
        }

        // Try to load from style-guides directory
        let style_guide_path = self
            .workspace_root
            .join("style-guides")
            .join(format!("{}.md", language));

        if style_guide_path.exists() {
            let content = std::fs::read_to_string(&style_guide_path)?;
            let conventions = StandardsParser::parse_naming_conventions(&content, language)?;
            self.cache
                .set_naming(language.to_string(), conventions.clone());
            return Ok(conventions);
        }

        // Try file-naming.md for general patterns
        let file_naming_path = self
            .workspace_root
            .join("style-guides")
            .join("file-naming.md");
        if file_naming_path.exists() {
            let content = std::fs::read_to_string(&file_naming_path)?;
            let conventions = StandardsParser::parse_naming_conventions(&content, language)?;
            self.cache
                .set_naming(language.to_string(), conventions.clone());
            return Ok(conventions);
        }

        // Return fallback defaults if no standards file found
        let conventions = FallbackProvider::default_naming_conventions(language);
        self.cache
            .set_naming(language.to_string(), conventions.clone());
        Ok(conventions)
    }

    /// Load folder structures for a language and optional framework
    pub fn load_folder_structures(
        &self,
        language: &str,
        framework: Option<&str>,
    ) -> Result<FolderStructures> {
        let cache_key = if let Some(fw) = framework {
            format!("{}-{}", language, fw)
        } else {
            language.to_string()
        };

        // Check cache first
        if let Some(structures) = self.cache.get_folders(&cache_key) {
            return Ok(structures);
        }

        // Try framework-specific file first
        if let Some(fw) = framework {
            let project_structure_path = self
                .workspace_root
                .join("best-practices")
                .join("project-structures")
                .join(format!("{}-{}.md", language, fw));

            if project_structure_path.exists() {
                let content = std::fs::read_to_string(&project_structure_path)?;
                let structures =
                    StandardsParser::parse_folder_structures(&content, language, Some(fw))?;
                self.cache.set_folders(cache_key, structures.clone());
                return Ok(structures);
            }
        }

        // Try language-specific file
        let project_structure_path = self
            .workspace_root
            .join("best-practices")
            .join("project-structures")
            .join(format!("{}.md", language));

        if project_structure_path.exists() {
            let content = std::fs::read_to_string(&project_structure_path)?;
            let structures =
                StandardsParser::parse_folder_structures(&content, language, framework)?;
            self.cache.set_folders(cache_key, structures.clone());
            return Ok(structures);
        }

        // Return fallback defaults if no standards file found
        let structures = FallbackProvider::default_folder_structures(language, framework);
        self.cache.set_folders(cache_key, structures.clone());
        Ok(structures)
    }

    /// Load coding standards for a language
    pub fn load_coding_standards(&self, language: &str) -> Result<CodingStandards> {
        // Check cache first
        if let Some(standards) = self.cache.get_standards(language) {
            return Ok(standards);
        }

        // Try to load from style-guides directory
        let style_guide_path = self
            .workspace_root
            .join("style-guides")
            .join(format!("{}.md", language));

        if style_guide_path.exists() {
            let content = std::fs::read_to_string(&style_guide_path)?;
            let standards = StandardsParser::parse_coding_standards(&content, language)?;
            self.cache
                .set_standards(language.to_string(), standards.clone());
            return Ok(standards);
        }

        // Try CODING-STANDARDS.md
        let coding_standards_path = self
            .workspace_root
            .join("style-guides")
            .join("CODING-STANDARDS.md");
        if coding_standards_path.exists() {
            let content = std::fs::read_to_string(&coding_standards_path)?;
            let standards = StandardsParser::parse_coding_standards(&content, language)?;
            self.cache
                .set_standards(language.to_string(), standards.clone());
            return Ok(standards);
        }

        // Return fallback defaults if no standards file found
        let standards = FallbackProvider::default_coding_standards(language);
        self.cache
            .set_standards(language.to_string(), standards.clone());
        Ok(standards)
    }

    /// Load template conventions
    pub fn load_template_conventions(&self) -> Result<TemplateConventions> {
        // Check cache first
        if let Some(conventions) = self.cache.get_template_conventions() {
            return Ok(conventions);
        }

        // Try to load from templates directory
        let templates_readme = self.workspace_root.join("templates").join("README.md");

        if templates_readme.exists() {
            let content = std::fs::read_to_string(&templates_readme)?;
            let conventions = StandardsParser::parse_template_conventions(&content)?;
            self.cache.set_template_conventions(conventions.clone());
            return Ok(conventions);
        }

        // Return fallback defaults if no standards file found
        let conventions = FallbackProvider::default_template_conventions();
        self.cache.set_template_conventions(conventions.clone());
        Ok(conventions)
    }

    /// Reload all standards from files (clear cache)
    pub fn reload_standards(&self) -> Result<()> {
        self.cache.clear();
        println!("✓ Standards reloaded from workspace files");
        Ok(())
    }

    /// Validate all standards files
    pub fn validate_standards(&self) -> Result<Vec<String>> {
        let mut issues = Vec::new();

        // Check if style-guides directory exists
        let style_guides_path = self.workspace_root.join("style-guides");
        if !style_guides_path.exists() {
            issues.push("style-guides directory not found".to_string());
        }

        // Check if best-practices directory exists
        let best_practices_path = self.workspace_root.join("best-practices");
        if !best_practices_path.exists() {
            issues.push("best-practices directory not found".to_string());
        }

        // Check if templates directory exists
        let templates_path = self.workspace_root.join("templates");
        if !templates_path.exists() {
            issues.push("templates directory not found".to_string());
        }

        // Try to load standards for common languages
        let languages = vec!["typescript", "rust", "python", "kotlin", "go", "java"];
        for language in languages {
            if let Err(e) = self.load_naming_conventions(language) {
                issues.push(format!(
                    "Failed to load naming conventions for {}: {}",
                    language, e
                ));
            }
        }

        Ok(issues)
    }

    /// Get the workspace root path
    pub fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }

    /// Get a reference to the cache
    pub fn cache(&self) -> &StandardsCache {
        &self.cache
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_loader_with_defaults() {
        let temp_dir = TempDir::new().unwrap();
        let loader = WorkspaceStandardsLoader::new(temp_dir.path().to_path_buf());

        let conventions = loader.load_naming_conventions("typescript").unwrap();
        assert_eq!(conventions.language, "typescript");
    }

    #[test]
    fn test_cache_hit() {
        let temp_dir = TempDir::new().unwrap();
        let loader = WorkspaceStandardsLoader::new(temp_dir.path().to_path_buf());

        // First load
        let conventions1 = loader.load_naming_conventions("typescript").unwrap();

        // Second load should come from cache
        let conventions2 = loader.load_naming_conventions("typescript").unwrap();

        assert_eq!(conventions1.language, conventions2.language);
    }

    #[test]
    fn test_reload_clears_cache() {
        let temp_dir = TempDir::new().unwrap();
        let loader = WorkspaceStandardsLoader::new(temp_dir.path().to_path_buf());

        // Load something into cache
        let _ = loader.load_naming_conventions("typescript").unwrap();
        assert!(!loader.cache().is_empty());

        // Reload should clear cache
        let _ = loader.reload_standards().unwrap();
        assert!(loader.cache().is_empty());
    }
}
