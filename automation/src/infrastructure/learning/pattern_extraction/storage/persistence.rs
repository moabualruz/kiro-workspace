//! Pattern persistence operations
//!
//! This module handles storing new patterns, updating existing patterns,
//! and maintaining pattern history.

use crate::infrastructure::learning::pattern_extraction::models::*;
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

