// Contradiction Detector
// Scans for contradictory standards and conflicting guidance

use std::collections::HashMap;
use std::path::Path;
use std::fs;

#[derive(Debug, Clone)]
pub struct Contradiction {
    pub contradiction_type: ContradictionType,
    pub location_1: String,
    pub location_2: String,
    pub description: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ContradictionType {
    ConflictingGuidance,
    ConflictingStandards,
    ConflictingRequirements,
    InconsistentNaming,
    ConflictingDefinitions,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone)]
pub struct ContradictionDetectionResult {
    pub total_documents_scanned: usize,
    pub contradictions_found: Vec<Contradiction>,
    pub has_critical_contradictions: bool,
}

pub struct ContradictionDetector {
    keywords_to_check: Vec<String>,
}

impl ContradictionDetector {
    pub fn new() -> Self {
        Self {
            keywords_to_check: vec![
                "SHALL".to_string(),
                "MUST".to_string(),
                "SHOULD".to_string(),
                "standard".to_string(),
                "requirement".to_string(),
                "guideline".to_string(),
                "best practice".to_string(),
            ],
        }
    }

    /// Detects contradictions in documents
    pub fn detect_contradictions(&self, workspace_root: &Path) -> ContradictionDetectionResult {
        let mut contradictions = Vec::new();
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

        // Check for contradictions between documents
        let doc_list: Vec<_> = document_contents.keys().collect();
        for i in 0..doc_list.len() {
            for j in (i + 1)..doc_list.len() {
                let doc1 = doc_list[i];
                let doc2 = doc_list[j];
                let content1 = &document_contents[doc1];
                let content2 = &document_contents[doc2];

                // Check for conflicting standards
                if self.has_conflicting_standards(content1, content2) {
                    contradictions.push(Contradiction {
                        contradiction_type: ContradictionType::ConflictingStandards,
                        location_1: doc1.clone(),
                        location_2: doc2.clone(),
                        description: "Documents contain conflicting standards".to_string(),
                        severity: Severity::High,
                    });
                }

                // Check for conflicting guidance
                if self.has_conflicting_guidance(content1, content2) {
                    contradictions.push(Contradiction {
                        contradiction_type: ContradictionType::ConflictingGuidance,
                        location_1: doc1.clone(),
                        location_2: doc2.clone(),
                        description: "Documents contain conflicting guidance".to_string(),
                        severity: Severity::Medium,
                    });
                }

                // Check for inconsistent naming
                if self.has_inconsistent_naming(content1, content2) {
                    contradictions.push(Contradiction {
                        contradiction_type: ContradictionType::InconsistentNaming,
                        location_1: doc1.clone(),
                        location_2: doc2.clone(),
                        description: "Documents use inconsistent terminology".to_string(),
                        severity: Severity::Low,
                    });
                }
            }
        }

        let has_critical_contradictions = contradictions.iter().any(|c| c.severity == Severity::High);

        ContradictionDetectionResult {
            total_documents_scanned: documents.len(),
            contradictions_found: contradictions,
            has_critical_contradictions,
        }
    }

    /// Scans directory for markdown documents
    fn scan_documents(&self, path: &Path, documents: &mut Vec<String>) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    // Recursively scan subdirectories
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

    /// Checks if two documents have conflicting standards
    fn has_conflicting_standards(&self, content1: &str, content2: &str) -> bool {
        // Look for SHALL statements that contradict each other
        let shall_statements1: Vec<&str> = content1.lines().filter(|l| l.contains("SHALL")).collect();
        let shall_statements2: Vec<&str> = content2.lines().filter(|l| l.contains("SHALL")).collect();

        // Simple heuristic: if both have SHALL statements about the same topic but different requirements
        if !shall_statements1.is_empty() && !shall_statements2.is_empty() {
            // Check for negation patterns that might indicate contradiction
            for stmt1 in &shall_statements1 {
                for stmt2 in &shall_statements2 {
                    if self.are_contradictory_statements(stmt1, stmt2) {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// Checks if two documents have conflicting guidance
    fn has_conflicting_guidance(&self, content1: &str, content2: &str) -> bool {
        // Look for "best practice" or "guideline" statements that might conflict
        let guidance1: Vec<&str> = content1
            .lines()
            .filter(|l| l.contains("best practice") || l.contains("guideline") || l.contains("recommend"))
            .collect();
        let guidance2: Vec<&str> = content2
            .lines()
            .filter(|l| l.contains("best practice") || l.contains("guideline") || l.contains("recommend"))
            .collect();

        // Check for opposing recommendations
        if !guidance1.is_empty() && !guidance2.is_empty() {
            for g1 in &guidance1 {
                for g2 in &guidance2 {
                    if self.are_contradictory_statements(g1, g2) {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// Checks if two documents use inconsistent naming
    fn has_inconsistent_naming(&self, content1: &str, content2: &str) -> bool {
        // Extract key terms from both documents
        let terms1 = self.extract_key_terms(content1);
        let terms2 = self.extract_key_terms(content2);

        // Check for similar but differently named concepts
        for term1 in &terms1 {
            for term2 in &terms2 {
                if self.are_similar_terms(term1, term2) && term1 != term2 {
                    return true;
                }
            }
        }

        false
    }

    /// Checks if two statements are contradictory
    fn are_contradictory_statements(&self, stmt1: &str, stmt2: &str) -> bool {
        let stmt1_lower = stmt1.to_lowercase();
        let stmt2_lower = stmt2.to_lowercase();

        // Check for explicit negation patterns
        if (stmt1_lower.contains("must not") || stmt1_lower.contains("shall not"))
            && (stmt2_lower.contains("must") || stmt2_lower.contains("shall"))
            && !stmt2_lower.contains("must not")
            && !stmt2_lower.contains("shall not")
        {
            // Extract the subject to see if they're about the same thing
            return self.have_same_subject(stmt1, stmt2);
        }

        false
    }

    /// Checks if two statements have the same subject
    fn have_same_subject(&self, stmt1: &str, stmt2: &str) -> bool {
        // Simple heuristic: check if they share significant words
        let words1: Vec<&str> = stmt1.split_whitespace().collect();
        let words2: Vec<&str> = stmt2.split_whitespace().collect();

        let mut common_words = 0;
        for word1 in &words1 {
            if words2.contains(word1) && word1.len() > 3 {
                common_words += 1;
            }
        }

        common_words >= 2
    }

    /// Extracts key terms from content
    fn extract_key_terms(&self, content: &str) -> Vec<String> {
        let mut terms = Vec::new();
        for line in content.lines() {
            if line.contains("**") {
                // Extract bold terms
                let parts: Vec<&str> = line.split("**").collect();
                for (i, part) in parts.iter().enumerate() {
                    if i % 2 == 1 {
                        terms.push(part.to_string());
                    }
                }
            }
        }
        terms
    }

    /// Checks if two terms are similar (simple Levenshtein-like check)
    fn are_similar_terms(&self, term1: &str, term2: &str) -> bool {
        let t1 = term1.to_lowercase();
        let t2 = term2.to_lowercase();

        // Check if one contains the other
        if t1.contains(&t2) || t2.contains(&t1) {
            return true;
        }

        // Check for common prefixes
        let min_len = t1.len().min(t2.len());
        if min_len > 3 {
            let common_prefix = t1.chars().zip(t2.chars()).take_while(|(a, b)| a == b).count();
            if common_prefix >= min_len / 2 {
                return true;
            }
        }

        false
    }
}

impl Default for ContradictionDetector {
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
    fn test_contradiction_detector_finds_similar_terms() {
        let detector = ContradictionDetector::new();

        assert!(detector.are_similar_terms("authentication", "auth"));
        assert!(detector.are_similar_terms("UserService", "User"));
        assert!(!detector.are_similar_terms("apple", "orange"));
    }

    #[test]
    fn test_contradiction_detector_scans_documents() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create test markdown files
        fs::write(root.join("doc1.md"), "# Document 1\nTHE system SHALL validate input").unwrap();
        fs::write(root.join("doc2.md"), "# Document 2\nTHE system SHALL NOT validate input").unwrap();

        let detector = ContradictionDetector::new();
        let result = detector.detect_contradictions(root);

        assert_eq!(result.total_documents_scanned, 2);
    }

    #[test]
    fn test_contradiction_detector_has_same_subject() {
        let detector = ContradictionDetector::new();

        let stmt1 = "THE system SHALL validate all input";
        let stmt2 = "THE system SHALL NOT validate input";

        assert!(detector.have_same_subject(stmt1, stmt2));
    }
}
