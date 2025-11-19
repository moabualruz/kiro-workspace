//! Pattern persistence operations
//!
//! This module handles storing new patterns, updating existing patterns,
//! and maintaining pattern history.

use crate::learning::pattern_extraction::models::*;
use anyhow::Result;
use chrono::Utc;
use std::collections::HashMap;
use uuid::Uuid;

/// Pattern persistence manager
pub struct PatternPersistenceManager {
    patterns: HashMap<String, ExtractedPattern>,
    history: HashMap<String, Vec<ExtractedPattern>>,
}

impl PatternPersistenceManager {
    /// Create a new persistence manager
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            history: HashMap::new(),
        }
    }

    /// Store a new pattern or update an existing one
    pub fn store_pattern(&mut self, mut pattern: ExtractedPattern) -> Result<String> {
        // Generate ID if not present
        let pattern_id = if pattern.id.is_empty() {
            Uuid::new_v4().to_string()
        } else {
            pattern.id.clone()
        };

        pattern.id = pattern_id.clone();

        // Check if pattern already exists
        if let Some(existing) = self.patterns.get(&pattern_id) {
            // Update frequency and confidence
            let mut updated = pattern.clone();
            updated.frequency = existing.frequency + pattern.frequency;

            // Recalculate confidence based on frequency
            updated.confidence = self.calculate_confidence(updated.frequency);

            // Store updated pattern
            self.patterns.insert(pattern_id.clone(), updated.clone());

            // Add to history
            self.history
                .entry(pattern_id.clone())
                .or_insert_with(Vec::new)
                .push(updated);
        } else {
            // Store new pattern
            self.patterns.insert(pattern_id.clone(), pattern.clone());

            // Initialize history
            self.history
                .entry(pattern_id.clone())
                .or_insert_with(Vec::new)
                .push(pattern);
        }

        Ok(pattern_id)
    }

    /// Get a pattern by ID
    pub fn get_pattern(&self, pattern_id: &str) -> Option<ExtractedPattern> {
        self.patterns.get(pattern_id).cloned()
    }

    /// Get all patterns
    pub fn get_all_patterns(&self) -> Vec<ExtractedPattern> {
        self.patterns.values().cloned().collect()
    }

    /// Get pattern history
    pub fn get_pattern_history(&self, pattern_id: &str) -> Vec<ExtractedPattern> {
        self.history
            .get(pattern_id)
            .map(|h| h.clone())
            .unwrap_or_default()
    }

    /// Update pattern frequency
    pub fn update_frequency(&mut self, pattern_id: &str, new_frequency: usize) -> Result<()> {
        // Calculate confidence before getting mutable reference
        let new_confidence = (new_frequency as f64) / 5.0;
        let new_confidence = new_confidence.min(1.0);

        if let Some(pattern) = self.patterns.get_mut(pattern_id) {
            pattern.frequency = new_frequency;
            pattern.confidence = new_confidence;
            pattern.extracted_at = Utc::now();

            // Add to history
            self.history
                .entry(pattern_id.to_string())
                .or_insert_with(Vec::new)
                .push(pattern.clone());

            Ok(())
        } else {
            Err(anyhow::anyhow!("Pattern not found: {}", pattern_id))
        }
    }

    /// Update pattern confidence
    pub fn update_confidence(&mut self, pattern_id: &str, new_confidence: f64) -> Result<()> {
        if new_confidence < 0.0 || new_confidence > 1.0 {
            return Err(anyhow::anyhow!(
                "Confidence must be between 0 and 1, got {}",
                new_confidence
            ));
        }

        if let Some(pattern) = self.patterns.get_mut(pattern_id) {
            pattern.confidence = new_confidence;
            pattern.extracted_at = Utc::now();

            // Add to history
            self.history
                .entry(pattern_id.to_string())
                .or_insert_with(Vec::new)
                .push(pattern.clone());

            Ok(())
        } else {
            Err(anyhow::anyhow!("Pattern not found: {}", pattern_id))
        }
    }

    /// Calculate confidence based on frequency
    fn calculate_confidence(&self, frequency: usize) -> f64 {
        // Confidence increases with frequency, capped at 1.0
        // Formula: min(frequency / 5.0, 1.0)
        // This means confidence reaches 0.8 at 4 observations and 1.0 at 5+
        let confidence = (frequency as f64) / 5.0;
        confidence.min(1.0)
    }

    /// Get patterns by type
    pub fn get_patterns_by_type(&self, pattern_type: PatternType) -> Vec<ExtractedPattern> {
        self.patterns
            .values()
            .filter(|p| p.pattern_type == pattern_type)
            .cloned()
            .collect()
    }

    /// Get patterns by confidence threshold
    pub fn get_patterns_by_confidence(&self, min_confidence: f64) -> Vec<ExtractedPattern> {
        self.patterns
            .values()
            .filter(|p| p.confidence >= min_confidence)
            .cloned()
            .collect()
    }

    /// Get pattern count
    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }

    /// Get history count for a pattern
    pub fn history_count(&self, pattern_id: &str) -> usize {
        self.history
            .get(pattern_id)
            .map(|h| h.len())
            .unwrap_or(0)
    }
}

impl Default for PatternPersistenceManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_pattern(id: &str, pattern_type: PatternType) -> ExtractedPattern {
        ExtractedPattern {
            id: id.to_string(),
            pattern_type,
            description: "Test pattern".to_string(),
            source_file: "test.rs".to_string(),
            source_location: CodeLocation {
                line: 1,
                column: 1,
                end_line: 1,
                end_column: 10,
            },
            frequency: 1,
            confidence: 0.2,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        }
    }

    #[test]
    fn test_store_new_pattern() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        assert!(!id.is_empty());
        assert_eq!(manager.pattern_count(), 1);
    }

    #[test]
    fn test_store_duplicate_pattern_updates_frequency() {
        let mut manager = PatternPersistenceManager::new();
        let pattern1 = create_test_pattern("test-id", PatternType::Naming);

        let id1 = manager.store_pattern(pattern1).unwrap();
        assert_eq!(manager.pattern_count(), 1);

        let mut pattern2 = create_test_pattern("test-id", PatternType::Naming);
        pattern2.frequency = 2;

        let id2 = manager.store_pattern(pattern2).unwrap();
        assert_eq!(id1, id2);
        assert_eq!(manager.pattern_count(), 1);

        let stored = manager.get_pattern(&id1).unwrap();
        assert_eq!(stored.frequency, 3); // 1 + 2
    }

    #[test]
    fn test_confidence_calculation() {
        let mut manager = PatternPersistenceManager::new();
        let mut pattern = create_test_pattern("", PatternType::Naming);

        // Test confidence at different frequencies
        pattern.frequency = 1;
        let id = manager.store_pattern(pattern.clone()).unwrap();
        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 0.2); // 1/5

        manager.update_frequency(&id, 5).unwrap();
        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 1.0); // 5/5 = 1.0

        manager.update_frequency(&id, 10).unwrap();
        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 1.0); // capped at 1.0
    }

    #[test]
    fn test_get_pattern_history() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        assert_eq!(manager.history_count(&id), 1);

        manager.update_frequency(&id, 2).unwrap();
        assert_eq!(manager.history_count(&id), 2);

        let history = manager.get_pattern_history(&id);
        assert_eq!(history.len(), 2);
    }

    #[test]
    fn test_get_patterns_by_type() {
        let mut manager = PatternPersistenceManager::new();

        let pattern1 = create_test_pattern("", PatternType::Naming);
        let pattern2 = create_test_pattern("", PatternType::Architectural);
        let pattern3 = create_test_pattern("", PatternType::Naming);

        manager.store_pattern(pattern1).unwrap();
        manager.store_pattern(pattern2).unwrap();
        manager.store_pattern(pattern3).unwrap();

        let naming_patterns = manager.get_patterns_by_type(PatternType::Naming);
        assert_eq!(naming_patterns.len(), 2);

        let arch_patterns = manager.get_patterns_by_type(PatternType::Architectural);
        assert_eq!(arch_patterns.len(), 1);
    }

    #[test]
    fn test_get_patterns_by_confidence() {
        let mut manager = PatternPersistenceManager::new();

        let mut pattern1 = create_test_pattern("", PatternType::Naming);
        pattern1.confidence = 0.9;

        let mut pattern2 = create_test_pattern("", PatternType::Naming);
        pattern2.confidence = 0.5;

        manager.store_pattern(pattern1).unwrap();
        manager.store_pattern(pattern2).unwrap();

        let high_confidence = manager.get_patterns_by_confidence(0.8);
        assert_eq!(high_confidence.len(), 1);

        let all_patterns = manager.get_patterns_by_confidence(0.0);
        assert_eq!(all_patterns.len(), 2);
    }

    #[test]
    fn test_update_confidence() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        manager.update_confidence(&id, 0.95).unwrap();

        let stored = manager.get_pattern(&id).unwrap();
        assert_eq!(stored.confidence, 0.95);
    }

    #[test]
    fn test_update_confidence_invalid() {
        let mut manager = PatternPersistenceManager::new();
        let pattern = create_test_pattern("", PatternType::Naming);

        let id = manager.store_pattern(pattern).unwrap();
        let result = manager.update_confidence(&id, 1.5);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_all_patterns() {
        let mut manager = PatternPersistenceManager::new();

        let pattern1 = create_test_pattern("", PatternType::Naming);
        let pattern2 = create_test_pattern("", PatternType::Architectural);

        manager.store_pattern(pattern1).unwrap();
        manager.store_pattern(pattern2).unwrap();

        let all = manager.get_all_patterns();
        assert_eq!(all.len(), 2);
    }
}
