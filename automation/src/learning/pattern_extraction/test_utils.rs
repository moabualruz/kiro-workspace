//! Test utilities for pattern extraction

use crate::learning::pattern_extraction::models::*;

/// Utility for comparing patterns in tests
pub struct PatternComparator;

impl PatternComparator {
    /// Compare two naming patterns for equality
    pub fn compare_naming_patterns(
        pattern1: &NamingPattern,
        pattern2: &NamingPattern,
    ) -> bool {
        pattern1.identifier_name == pattern2.identifier_name
            && pattern1.identifier_type == pattern2.identifier_type
            && pattern1.naming_convention == pattern2.naming_convention
    }

    /// Compare two architectural patterns for equality
    pub fn compare_architectural_patterns(
        pattern1: &ArchitecturalPattern,
        pattern2: &ArchitecturalPattern,
    ) -> bool {
        pattern1.pattern_name == pattern2.pattern_name
            && pattern1.pattern_type == pattern2.pattern_type
            && pattern1.involved_files == pattern2.involved_files
            && pattern1.involved_modules == pattern2.involved_modules
    }

    /// Compare two domain patterns for equality
    pub fn compare_domain_patterns(
        pattern1: &DomainPattern,
        pattern2: &DomainPattern,
    ) -> bool {
        pattern1.pattern_name == pattern2.pattern_name
            && pattern1.pattern_type == pattern2.pattern_type
            && pattern1.entity_references == pattern2.entity_references
    }

    /// Compare two style patterns for equality
    pub fn compare_style_patterns(
        pattern1: &CodeStylePattern,
        pattern2: &CodeStylePattern,
    ) -> bool {
        pattern1.pattern_name == pattern2.pattern_name
            && pattern1.pattern_type == pattern2.pattern_type
            && pattern1.language == pattern2.language
    }
}

/// Mock implementation of CodeParser for testing
pub struct MockCodeParser;

impl MockCodeParser {
    pub fn new() -> Self {
        MockCodeParser
    }
}

impl Default for MockCodeParser {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock implementation of NamingPatternExtractor for testing
pub struct MockNamingPatternExtractor;

impl MockNamingPatternExtractor {
    pub fn new() -> Self {
        MockNamingPatternExtractor
    }
}

impl Default for MockNamingPatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock implementation of ArchitecturalPatternExtractor for testing
pub struct MockArchitecturalPatternExtractor;

impl MockArchitecturalPatternExtractor {
    pub fn new() -> Self {
        MockArchitecturalPatternExtractor
    }
}

impl Default for MockArchitecturalPatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock implementation of DomainPatternExtractor for testing
pub struct MockDomainPatternExtractor;

impl MockDomainPatternExtractor {
    pub fn new() -> Self {
        MockDomainPatternExtractor
    }
}

impl Default for MockDomainPatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock implementation of CodeStylePatternExtractor for testing
pub struct MockCodeStylePatternExtractor;

impl MockCodeStylePatternExtractor {
    pub fn new() -> Self {
        MockCodeStylePatternExtractor
    }
}

impl Default for MockCodeStylePatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock implementation of MetadataCalculator for testing
pub struct MockMetadataCalculator;

impl MockMetadataCalculator {
    pub fn new() -> Self {
        MockMetadataCalculator
    }
}

impl Default for MockMetadataCalculator {
    fn default() -> Self {
        Self::new()
    }
}

/// Mock implementation of PatternStorage for testing
pub struct MockPatternStorage {
    patterns: std::sync::Arc<parking_lot::Mutex<Vec<ExtractedPattern>>>,
}

impl MockPatternStorage {
    pub fn new() -> Self {
        MockPatternStorage {
            patterns: std::sync::Arc::new(parking_lot::Mutex::new(Vec::new())),
        }
    }

    pub fn get_stored_patterns(&self) -> Vec<ExtractedPattern> {
        self.patterns.lock().clone()
    }
}

impl Default for MockPatternStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_comparator_naming() {
        let pattern1 = NamingPattern {
            identifier_name: "UserService".to_string(),
            identifier_type: IdentifierType::Class,
            naming_convention: NamingConvention::PascalCase,
            context: "class".to_string(),
        };

        let pattern2 = NamingPattern {
            identifier_name: "UserService".to_string(),
            identifier_type: IdentifierType::Class,
            naming_convention: NamingConvention::PascalCase,
            context: "different context".to_string(),
        };

        assert!(PatternComparator::compare_naming_patterns(&pattern1, &pattern2));
    }

    #[test]
    fn test_mock_storage_creation() {
        let storage = MockPatternStorage::new();
        assert_eq!(storage.get_stored_patterns().len(), 0);
    }
}
