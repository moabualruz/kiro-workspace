// Coverage Analyzer
// Verifies standards are represented across documents and identifies gaps

use std::collections::HashMap;
use std::path::Path;
use std::fs;

#[derive(Debug, Clone)]
pub struct CoverageGap {
    pub standard_id: String,
    pub standard_name: String,
    pub missing_locations: Vec<String>,
    pub description: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone)]
pub struct CoverageAnalysisResult {
    pub total_standards_checked: usize,
    pub total_documents_scanned: usize,
    pub fully_covered_standards: usize,
    pub partially_covered_standards: usize,
    pub uncovered_standards: usize,
    pub coverage_gaps: Vec<CoverageGap>,
    pub coverage_percentage: f64,
}

pub struct CoverageAnalyzer {
    canonical_folders: Vec<String>,
}

impl CoverageAnalyzer {
    pub fn new() -> Self {
        Self {
            canonical_folders: vec![
                "best-practices".to_string(),
                "boilerplates".to_string(),
                "checklists".to_string(),
                "knowledge-base".to_string(),
                "operations".to_string(),
                "projects".to_string(),
                "shared".to_string(),
                "style-guides".to_string(),
                "templates".to_string(),
                ".kiro/steering".to_string(),
            ],
        }
    }

    /// Analyzes coverage of standards across documents
    pub fn analyze_coverage(&self, workspace_root: &Path) -> CoverageAnalysisResult {
        let mut standards = HashMap::new();
        let mut documents = Vec::new();
        let mut document_contents: HashMap<String, String> = HashMap::new();

        // Scan all markdown files
        self.scan_documents(workspace_root, &mut documents);

        // Read document contents
        for doc_path in &documents {
            if let Ok(content) = fs::read_to_string(doc_path) {
                document_contents.insert(doc_path.clone(), content);
            }
        }

        // Extract standards from documents
        for (doc_path, content) in &document_contents {
            let doc_standards = self.extract_standards(content);
            for standard in doc_standards {
                standards
                    .entry(standard.clone())
                    .or_insert_with(Vec::new)
                    .push(doc_path.clone());
            }
        }

        // Analyze coverage
        let mut coverage_gaps = Vec::new();
        let mut fully_covered = 0;
        let mut partially_covered = 0;
        let mut uncovered = 0;

        for (standard_id, locations) in &standards {
            let expected_locations = self.get_expected_locations_for_standard(standard_id);
            let missing_locations: Vec<String> = expected_locations
                .iter()
                .filter(|loc| !locations.iter().any(|l| l.contains(loc.as_str())))
                .cloned()
                .collect();

            if missing_locations.is_empty() {
                fully_covered += 1;
            } else if missing_locations.len() < expected_locations.len() {
                partially_covered += 1;
                coverage_gaps.push(CoverageGap {
                    standard_id: standard_id.clone(),
                    standard_name: standard_id.clone(),
                    missing_locations: missing_locations.clone(),
                    description: format!(
                        "Standard '{}' is missing from {} locations",
                        standard_id,
                        missing_locations.len()
                    ),
                    severity: Severity::Medium,
                });
            } else {
                uncovered += 1;
                coverage_gaps.push(CoverageGap {
                    standard_id: standard_id.clone(),
                    standard_name: standard_id.clone(),
                    missing_locations: expected_locations.clone(),
                    description: format!("Standard '{}' is not represented in any expected location", standard_id),
                    severity: Severity::High,
                });
            }
        }

        let total_standards = standards.len();
        let coverage_percentage = if total_standards > 0 {
            ((fully_covered as f64) / (total_standards as f64)) * 100.0
        } else {
            100.0
        };

        CoverageAnalysisResult {
            total_standards_checked: total_standards,
            total_documents_scanned: documents.len(),
            fully_covered_standards: fully_covered,
            partially_covered_standards: partially_covered,
            uncovered_standards: uncovered,
            coverage_gaps,
            coverage_percentage,
        }
    }

    /// Scans directory for markdown documents
    fn scan_documents(&self, path: &Path, documents: &mut Vec<String>) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    // Skip certain directories
                    if let Some(name) = entry_path.file_name() {
                        if let Some(name_str) = name.to_str() {
                            if name_str.starts_with('.') || name_str == "target" || name_str == "node_modules" {
                                continue;
                            }
                        }
                    }
                    self.scan_documents(&entry_path, documents);
                } else if entry_path.is_file() {
                    if let Some(ext) = entry_path.extension() {
                        if ext == "md" {
                            documents.push(entry_path.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
    }

    /// Extracts standards from document content
    fn extract_standards(&self, content: &str) -> Vec<String> {
        let mut standards = Vec::new();

        for line in content.lines() {
            // Look for standard definitions
            if line.contains("Standard:") || line.contains("standard:") {
                if let Some(standard_name) = line.split(':').nth(1) {
                    standards.push(standard_name.trim().to_string());
                }
            }

            // Look for requirement patterns
            if line.contains("Requirement") && line.contains("SHALL") {
                standards.push(line.trim().to_string());
            }

            // Look for best practice patterns
            if line.contains("Best Practice:") || line.contains("best practice:") {
                if let Some(practice_name) = line.split(':').nth(1) {
                    standards.push(practice_name.trim().to_string());
                }
            }
        }

        standards
    }

    /// Gets expected locations for a standard
    fn get_expected_locations_for_standard(&self, standard_id: &str) -> Vec<String> {
        let mut locations = Vec::new();

        // Determine expected locations based on standard type
        if standard_id.to_lowercase().contains("architecture") {
            locations.push("knowledge-base/architecture".to_string());
            locations.push("best-practices/architecture".to_string());
        } else if standard_id.to_lowercase().contains("testing") {
            locations.push("best-practices/testing".to_string());
            locations.push("knowledge-base".to_string());
        } else if standard_id.to_lowercase().contains("security") {
            locations.push("best-practices/security".to_string());
            locations.push(".kiro/steering".to_string());
        } else if standard_id.to_lowercase().contains("style") || standard_id.to_lowercase().contains("coding") {
            locations.push("style-guides".to_string());
            locations.push(".kiro/steering".to_string());
        } else if standard_id.to_lowercase().contains("template") {
            locations.push("templates".to_string());
        } else if standard_id.to_lowercase().contains("checklist") {
            locations.push("checklists".to_string());
        } else {
            // Default: should be in knowledge-base or best-practices
            locations.push("knowledge-base".to_string());
            locations.push("best-practices".to_string());
        }

        locations
    }

    /// Checks if a standard is fully represented
    pub fn is_standard_fully_represented(&self, standard_id: &str, locations: &[String]) -> bool {
        let expected = self.get_expected_locations_for_standard(standard_id);
        expected.iter().all(|exp| locations.iter().any(|loc| loc.contains(exp)))
    }
}

impl Default for CoverageAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_coverage_analyzer_extracts_standards() {
        let analyzer = CoverageAnalyzer::new();
        let content = "# Document\n\nStandard: Authentication\n\nBest Practice: Use OAuth 2.0";

        let standards = analyzer.extract_standards(content);
        assert!(!standards.is_empty());
    }

    #[test]
    fn test_coverage_analyzer_gets_expected_locations() {
        let analyzer = CoverageAnalyzer::new();

        let arch_locations = analyzer.get_expected_locations_for_standard("Architecture Pattern");
        assert!(arch_locations.iter().any(|l| l.contains("architecture")));

        let test_locations = analyzer.get_expected_locations_for_standard("Testing Strategy");
        assert!(test_locations.iter().any(|l| l.contains("testing")));
    }

    #[test]
    fn test_coverage_analyzer_checks_full_representation() {
        let analyzer = CoverageAnalyzer::new();

        let locations = vec![
            "knowledge-base/architecture".to_string(),
            "best-practices/architecture".to_string(),
        ];

        assert!(analyzer.is_standard_fully_represented("Architecture Pattern", &locations));
    }

    #[test]
    fn test_coverage_analyzer_scans_documents() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create test markdown files
        fs::write(root.join("doc1.md"), "# Document 1").unwrap();
        fs::write(root.join("doc2.md"), "# Document 2").unwrap();

        let analyzer = CoverageAnalyzer::new();
        let result = analyzer.analyze_coverage(root);

        assert_eq!(result.total_documents_scanned, 2);
    }
}
