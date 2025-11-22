use std::collections::HashMap;
use std::fs;
use std::path::Path;
use regex::Regex;

/// Represents an update made to a steering file
#[derive(Debug, Clone)]
pub struct SteeringUpdate {
    pub file_path: String,
    pub line_number: usize,
    pub old_reference: String,
    pub new_reference: String,
    pub update_type: UpdateType,
}

/// Type of update made to a steering file
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateType {
    LinkUpdate,
    LegacyRemoval,
    ClarityImprovement,
}

/// Result of steering file update
#[derive(Debug, Clone)]
pub struct SteeringUpdateResult {
    pub total_files_updated: usize,
    pub total_updates_made: usize,
    pub updates: Vec<SteeringUpdate>,
    pub files_with_errors: Vec<String>,
}

/// Updates steering files to point to canonical locations and remove legacy references
pub struct SteeringUpdater {
    reference_mappings: HashMap<String, String>,
    legacy_patterns: Vec<String>,
}

impl SteeringUpdater {
    /// Creates a new steering updater
    pub fn new(reference_mappings: HashMap<String, String>, legacy_patterns: Vec<String>) -> Self {
        Self {
            reference_mappings,
            legacy_patterns,
        }
    }

    /// Updates all steering files in the given directory
    pub fn update_steering_files(&self, steering_dir: &Path) -> Result<SteeringUpdateResult, String> {
        let mut result = SteeringUpdateResult {
            total_files_updated: 0,
            total_updates_made: 0,
            updates: Vec::new(),
            files_with_errors: Vec::new(),
        };

        if !steering_dir.exists() {
            return Err(format!("Steering directory does not exist: {:?}", steering_dir));
        }

        // Read all markdown files in steering directory
        let entries = fs::read_dir(steering_dir)
            .map_err(|e| format!("Failed to read steering directory: {}", e))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();

            if path.is_file() && path.extension().map_or(false, |ext| ext == "md") {
                match self.update_file(&path) {
                    Ok((updated, updates)) => {
                        if updated {
                            result.total_files_updated += 1;
                        }
                        result.total_updates_made += updates.len();
                        result.updates.extend(updates);
                    }
                    Err(e) => {
                        eprintln!("Error updating file {:?}: {}", path, e);
                        result.files_with_errors.push(path.to_string_lossy().to_string());
                    }
                }
            }
        }

        Ok(result)
    }

    /// Updates a single steering file
    pub fn update_file(&self, file_path: &Path) -> Result<(bool, Vec<SteeringUpdate>), String> {
        let content = fs::read_to_string(file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let mut updated_content = content.clone();
        let mut updates = Vec::new();
        let file_path_str = file_path.to_string_lossy().to_string();

        // Apply reference mappings
        for (old_ref, new_ref) in &self.reference_mappings {
            let link_pattern = format!(r"\({}\)", regex::escape(old_ref));
            let link_regex = Regex::new(&link_pattern)
                .map_err(|e| format!("Failed to compile regex: {}", e))?;

            for (line_number, line) in content.lines().enumerate() {
                if link_regex.is_match(line) {
                    let new_line = link_regex.replace(line, format!("({})", new_ref)).to_string();
                    updated_content = updated_content.replace(line, &new_line);
                    
                    updates.push(SteeringUpdate {
                        file_path: file_path_str.clone(),
                        line_number: line_number + 1,
                        old_reference: line.to_string(),
                        new_reference: new_line,
                        update_type: UpdateType::LinkUpdate,
                    });
                }
            }
        }

        // Remove legacy references
        for legacy_pattern in &self.legacy_patterns {
            let pattern = format!(r".*{}.*\n?", regex::escape(legacy_pattern));
            let regex = Regex::new(&pattern)
                .map_err(|e| format!("Failed to compile regex: {}", e))?;

            for (line_number, line) in content.lines().enumerate() {
                if regex.is_match(line) && !line.trim().is_empty() {
                    let old_line = line.to_string();
                    updated_content = updated_content.replace(&old_line, "");
                    
                    updates.push(SteeringUpdate {
                        file_path: file_path_str.clone(),
                        line_number: line_number + 1,
                        old_reference: old_line,
                        new_reference: String::new(),
                        update_type: UpdateType::LegacyRemoval,
                    });
                }
            }
        }

        // Write updated content if changes were made
        let file_updated = updated_content != content;
        if file_updated {
            fs::write(file_path, &updated_content)
                .map_err(|e| format!("Failed to write file: {}", e))?;
        }

        Ok((file_updated, updates))
    }

    /// Adds a reference mapping
    pub fn add_reference_mapping(&mut self, old_ref: String, new_ref: String) {
        self.reference_mappings.insert(old_ref, new_ref);
    }

    /// Adds a legacy pattern to remove
    pub fn add_legacy_pattern(&mut self, pattern: String) {
        self.legacy_patterns.push(pattern);
    }

    /// Gets all reference mappings
    pub fn get_reference_mappings(&self) -> &HashMap<String, String> {
        &self.reference_mappings
    }

    /// Gets all legacy patterns
    pub fn get_legacy_patterns(&self) -> &[String] {
        &self.legacy_patterns
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_steering_updater_creation() {
        let mut mappings = HashMap::new();
        mappings.insert("old/path".to_string(), "new/path".to_string());
        
        let updater = SteeringUpdater::new(mappings, vec!["legacy".to_string()]);
        assert_eq!(updater.get_reference_mappings().len(), 1);
        assert_eq!(updater.get_legacy_patterns().len(), 1);
    }

    #[test]
    fn test_add_reference_mapping() {
        let mut updater = SteeringUpdater::new(HashMap::new(), vec![]);
        updater.add_reference_mapping("old".to_string(), "new".to_string());
        
        assert_eq!(updater.get_reference_mappings().len(), 1);
        assert_eq!(updater.get_reference_mappings().get("old"), Some(&"new".to_string()));
    }

    #[test]
    fn test_add_legacy_pattern() {
        let mut updater = SteeringUpdater::new(HashMap::new(), vec![]);
        updater.add_legacy_pattern("legacy_pattern".to_string());
        
        assert_eq!(updater.get_legacy_patterns().len(), 1);
        assert_eq!(updater.get_legacy_patterns()[0], "legacy_pattern");
    }

    #[test]
    fn test_update_file_with_link_mapping() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = TempDir::new()?;
        let test_file = temp_dir.path().join("test.md");
        
        let content = r#"# Test File

[Link](../../architecture-patterns/rust/trait.md)
[Another](../../best-practices/rust/patterns.md)
"#;
        
        fs::write(&test_file, content)?;
        
        let mut mappings = HashMap::new();
        mappings.insert(
            "../../architecture-patterns/rust/trait.md".to_string(),
            "../../knowledge-base/architecture/rust/trait.md".to_string(),
        );
        
        let updater = SteeringUpdater::new(mappings, vec![]);
        let (updated, updates) = updater.update_file(&test_file)?;
        
        assert!(updated);
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].update_type, UpdateType::LinkUpdate);
        
        let new_content = fs::read_to_string(&test_file)?;
        assert!(new_content.contains("knowledge-base/architecture/rust/trait.md"));
        
        Ok(())
    }

    #[test]
    fn test_update_file_with_legacy_removal() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = TempDir::new()?;
        let test_file = temp_dir.path().join("test.md");
        
        let content = r#"# Test File

This is a legacy reference to architecture-patterns/
This should be kept.
"#;
        
        fs::write(&test_file, content)?;
        
        let updater = SteeringUpdater::new(HashMap::new(), vec!["architecture-patterns/".to_string()]);
        let (updated, updates) = updater.update_file(&test_file)?;
        
        assert!(updated);
        assert!(updates.iter().any(|u| u.update_type == UpdateType::LegacyRemoval));
        
        Ok(())
    }
}
