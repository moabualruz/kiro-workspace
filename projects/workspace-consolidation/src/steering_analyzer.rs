use std::fs;
use std::path::Path;
use regex::Regex;

/// Represents a reference found in a steering file
#[derive(Debug, Clone)]
pub struct SteeringReference {
    pub file_path: String,
    pub line_number: usize,
    pub reference_text: String,
    pub target_path: String,
    pub is_deleted_folder: bool,
    pub is_outdated: bool,
}

/// Result of steering file analysis
#[derive(Debug, Clone)]
pub struct SteeringAnalysisResult {
    pub total_files_analyzed: usize,
    pub total_references_found: usize,
    pub deleted_folder_references: Vec<SteeringReference>,
    pub outdated_structure_references: Vec<SteeringReference>,
    pub all_references: Vec<SteeringReference>,
}

/// Analyzes steering files for outdated references and deleted folder references
pub struct SteeringAnalyzer {
    deleted_folders: Vec<String>,
    #[allow(dead_code)]
    canonical_folders: Vec<String>,
}

impl SteeringAnalyzer {
    /// Creates a new steering analyzer
    pub fn new(deleted_folders: Vec<String>, canonical_folders: Vec<String>) -> Self {
        Self {
            deleted_folders,
            canonical_folders,
        }
    }

    /// Analyzes all steering files in the given directory
    pub fn analyze_steering_files(&self, steering_dir: &Path) -> Result<SteeringAnalysisResult, String> {
        let mut result = SteeringAnalysisResult {
            total_files_analyzed: 0,
            total_references_found: 0,
            deleted_folder_references: Vec::new(),
            outdated_structure_references: Vec::new(),
            all_references: Vec::new(),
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
                result.total_files_analyzed += 1;
                
                match self.analyze_file(&path) {
                    Ok(references) => {
                        result.total_references_found += references.len();
                        
                        for reference in references {
                            // Check if reference points to deleted folder
                            if self.is_deleted_folder_reference(&reference.target_path) {
                                result.deleted_folder_references.push(reference.clone());
                            }
                            
                            // Check if reference is outdated structure
                            if self.is_outdated_structure_reference(&reference.target_path) {
                                result.outdated_structure_references.push(reference.clone());
                            }
                            
                            result.all_references.push(reference);
                        }
                    }
                    Err(e) => {
                        eprintln!("Error analyzing file {:?}: {}", path, e);
                    }
                }
            }
        }

        Ok(result)
    }

    /// Analyzes a single steering file for references
    fn analyze_file(&self, file_path: &Path) -> Result<Vec<SteeringReference>, String> {
        let content = fs::read_to_string(file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let mut references = Vec::new();
        let file_path_str = file_path.to_string_lossy().to_string();

        // Pattern for markdown links: [text](path) or [text]: path
        let link_pattern = Regex::new(r"\[([^\]]+)\]\(([^)]+)\)")
            .map_err(|e| format!("Failed to compile regex: {}", e))?;

        // Pattern for reference-style links: [text]: path
        let ref_pattern = Regex::new(r"^\s*\[([^\]]+)\]:\s*(.+)$")
            .map_err(|e| format!("Failed to compile regex: {}", e))?;

        for (line_number, line) in content.lines().enumerate() {
            // Check inline links
            for cap in link_pattern.captures_iter(line) {
                if let Some(target) = cap.get(2) {
                    let target_path = target.as_str().to_string();
                    references.push(SteeringReference {
                        file_path: file_path_str.clone(),
                        line_number: line_number + 1,
                        reference_text: line.to_string(),
                        target_path,
                        is_deleted_folder: false,
                        is_outdated: false,
                    });
                }
            }

            // Check reference-style links
            if let Some(cap) = ref_pattern.captures(line) {
                if let Some(target) = cap.get(2) {
                    let target_path = target.as_str().trim().to_string();
                    references.push(SteeringReference {
                        file_path: file_path_str.clone(),
                        line_number: line_number + 1,
                        reference_text: line.to_string(),
                        target_path,
                        is_deleted_folder: false,
                        is_outdated: false,
                    });
                }
            }
        }

        Ok(references)
    }

    /// Checks if a reference points to a deleted folder
    fn is_deleted_folder_reference(&self, target_path: &str) -> bool {
        for deleted_folder in &self.deleted_folders {
            if target_path.contains(deleted_folder) {
                return true;
            }
        }
        false
    }

    /// Checks if a reference uses outdated structure
    fn is_outdated_structure_reference(&self, target_path: &str) -> bool {
        // Check for references to extra folders that should be consolidated
        let outdated_patterns = vec![
            "architecture-patterns/",
            "filesystem-structure/",
            "logging-and-observability/",
            "testing/",
            ".kiro/hooks/",
        ];

        for pattern in outdated_patterns {
            if target_path.contains(pattern) {
                return true;
            }
        }

        false
    }

    /// Suggests canonical location for a given reference
    pub fn suggest_canonical_location(&self, target_path: &str) -> Option<String> {
        // Map outdated paths to canonical locations
        let mappings = vec![
            ("architecture-patterns/", "knowledge-base/architecture/"),
            ("filesystem-structure/", "best-practices/project-structures/"),
            ("logging-and-observability/", "knowledge-base/observability/"),
            ("testing/", "best-practices/testing/"),
            (".kiro/hooks/", ".kiro/steering/"),
        ];

        for (outdated, canonical) in &mappings {
            if target_path.contains(outdated) {
                return Some(target_path.replace(outdated, canonical));
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_steering_analyzer_creation() {
        let analyzer = SteeringAnalyzer::new(
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        );
        assert_eq!(analyzer.deleted_folders.len(), 1);
        assert_eq!(analyzer.canonical_folders.len(), 1);
    }

    #[test]
    fn test_detect_deleted_folder_reference() {
        let analyzer = SteeringAnalyzer::new(
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        );
        
        assert!(analyzer.is_deleted_folder_reference("architecture-patterns/rust/trait.md"));
        assert!(!analyzer.is_deleted_folder_reference("best-practices/rust/trait.md"));
    }

    #[test]
    fn test_detect_outdated_structure() {
        let analyzer = SteeringAnalyzer::new(
            vec![],
            vec!["best-practices/".to_string()],
        );
        
        assert!(analyzer.is_outdated_structure_reference("architecture-patterns/rust/trait.md"));
        assert!(analyzer.is_outdated_structure_reference("logging-and-observability/metrics.md"));
        assert!(!analyzer.is_outdated_structure_reference("best-practices/rust/trait.md"));
    }

    #[test]
    fn test_suggest_canonical_location() {
        let analyzer = SteeringAnalyzer::new(vec![], vec![]);
        
        let result = analyzer.suggest_canonical_location("architecture-patterns/rust/trait.md");
        assert_eq!(result, Some("knowledge-base/architecture/rust/trait.md".to_string()));
        
        let result = analyzer.suggest_canonical_location("logging-and-observability/metrics.md");
        assert_eq!(result, Some("knowledge-base/observability/metrics.md".to_string()));
    }

    #[test]
    fn test_analyze_file_with_links() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = TempDir::new()?;
        let test_file = temp_dir.path().join("test.md");
        
        let content = r#"# Test File

[Link 1](../../knowledge-base/architecture/ddd.md)
[Link 2](../../architecture-patterns/rust/trait.md)
[Link 3]: ../../logging-and-observability/metrics.md
"#;
        
        fs::write(&test_file, content)?;
        
        let analyzer = SteeringAnalyzer::new(vec![], vec![]);
        let references = analyzer.analyze_file(&test_file)?;
        
        assert_eq!(references.len(), 3);
        assert!(references[0].target_path.contains("knowledge-base/architecture/ddd.md"));
        assert!(references[1].target_path.contains("architecture-patterns/rust/trait.md"));
        
        Ok(())
    }
}
