#![allow(clippy::needless_range_loop)]

//! Disagreement detection and resolution for AI-Automation Protocol

use crate::protocol::error::{ProtocolError, ProtocolResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

/// Disagreement between AI and Automation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Disagreement {
    pub id: String,
    pub request_id: String,
    pub ai_recommendation: String,
    pub automation_result: String,
    pub difference: String,
    pub severity: DisagreementSeverity,
    pub resolution_status: ResolutionStatus,
    pub developer_decision: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// Severity levels for disagreements
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DisagreementSeverity {
    Critical,
    High,
    Medium,
    Low,
}

/// Resolution status for disagreements
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ResolutionStatus {
    Pending,
    Approved,
    Rejected,
    Escalated,
}

impl Disagreement {
    /// Creates a new disagreement
    pub fn new(
        id: String,
        request_id: String,
        ai_recommendation: String,
        automation_result: String,
        difference: String,
        severity: DisagreementSeverity,
    ) -> Self {
        Self {
            id,
            request_id,
            ai_recommendation,
            automation_result,
            difference,
            severity,
            resolution_status: ResolutionStatus::Pending,
            developer_decision: None,
            timestamp: Utc::now(),
        }
    }

    /// Approves the disagreement
    pub fn approve(mut self, decision: String) -> Self {
        self.resolution_status = ResolutionStatus::Approved;
        self.developer_decision = Some(decision);
        self
    }

    /// Rejects the disagreement
    pub fn reject(mut self, decision: String) -> Self {
        self.resolution_status = ResolutionStatus::Rejected;
        self.developer_decision = Some(decision);
        self
    }

    /// Escalates the disagreement
    pub fn escalate(mut self) -> Self {
        self.resolution_status = ResolutionStatus::Escalated;
        self
    }
}

/// Trait for detecting disagreements between AI and Automation
pub trait DisagreementDetector {
    /// Detects disagreement between AI recommendation and automation result
    fn detect_disagreement(
        &self,
        request_id: &str,
        ai_recommendation: &str,
        automation_result: &str,
    ) -> ProtocolResult<Option<Disagreement>>;

    /// Classifies severity of disagreement
    fn classify_severity(&self, difference: &str) -> DisagreementSeverity;
}

/// Trait for escalating disagreements to developers
pub trait DisagreementEscalator {
    /// Escalates a critical disagreement to developer
    fn escalate_to_developer(&self, disagreement: &Disagreement) -> ProtocolResult<()>;

    /// Checks if disagreement requires escalation
    fn requires_escalation(&self, disagreement: &Disagreement) -> bool;
}

/// Default disagreement detector implementation
pub struct DefaultDisagreementDetector;

impl DefaultDisagreementDetector {
    /// Creates a new default disagreement detector
    pub fn new() -> Self {
        Self
    }

    /// Calculates similarity between two strings (0.0 to 1.0)
    fn calculate_similarity(&self, str1: &str, str2: &str) -> f64 {
        if str1 == str2 {
            return 1.0;
        }

        let len1 = str1.len();
        let len2 = str2.len();

        if len1 == 0 || len2 == 0 {
            return 0.0;
        }

        // Simple Levenshtein distance-based similarity
        let max_len = len1.max(len2);
        let distance = self.levenshtein_distance(str1, str2);
        1.0 - (distance as f64 / max_len as f64)
    }

    /// Calculates Levenshtein distance between two strings
    fn levenshtein_distance(&self, s1: &str, s2: &str) -> usize {
        let len1 = s1.len();
        let len2 = s2.len();

        if len1 == 0 {
            return len2;
        }
        if len2 == 0 {
            return len1;
        }

        let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];

        for i in 0..=len1 {
            matrix[i][0] = i;
        }
        for j in 0..=len2 {
            matrix[0][j] = j;
        }

        let s1_chars: Vec<char> = s1.chars().collect();
        let s2_chars: Vec<char> = s2.chars().collect();

        for i in 1..=len1 {
            for j in 1..=len2 {
                let cost = if s1_chars[i - 1] == s2_chars[j - 1] {
                    0
                } else {
                    1
                };
                matrix[i][j] = std::cmp::min(
                    std::cmp::min(
                        matrix[i - 1][j] + 1, // deletion
                        matrix[i][j - 1] + 1, // insertion
                    ),
                    matrix[i - 1][j - 1] + cost, // substitution
                );
            }
        }

        matrix[len1][len2]
    }
}

impl Default for DefaultDisagreementDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl DisagreementDetector for DefaultDisagreementDetector {
    fn detect_disagreement(
        &self,
        request_id: &str,
        ai_recommendation: &str,
        automation_result: &str,
    ) -> ProtocolResult<Option<Disagreement>> {
        // Calculate similarity between AI recommendation and automation result
        let similarity = self.calculate_similarity(ai_recommendation, automation_result);

        // If similarity is high (> 0.9), no disagreement
        if similarity > 0.9 {
            return Ok(None);
        }

        // Determine the difference
        let difference = format!(
            "AI recommendation differs from automation result. Similarity: {:.2}%",
            similarity * 100.0
        );

        // Classify severity based on similarity
        let severity = self.classify_severity(&difference);

        // Create disagreement record
        let disagreement = Disagreement::new(
            Uuid::new_v4().to_string(),
            request_id.to_string(),
            ai_recommendation.to_string(),
            automation_result.to_string(),
            difference,
            severity,
        );

        Ok(Some(disagreement))
    }

    fn classify_severity(&self, difference: &str) -> DisagreementSeverity {
        // Classify based on difference characteristics
        if difference.contains("critical") || difference.contains("error") {
            DisagreementSeverity::Critical
        } else if difference.contains("warning") || difference.contains("significant") {
            DisagreementSeverity::High
        } else if difference.contains("minor") || difference.contains("small") {
            DisagreementSeverity::Medium
        } else {
            DisagreementSeverity::Low
        }
    }
}

/// Default disagreement escalator implementation
pub struct DefaultDisagreementEscalator {
    escalation_log: Arc<std::sync::Mutex<Vec<Disagreement>>>,
}

impl DefaultDisagreementEscalator {
    /// Creates a new default disagreement escalator
    pub fn new() -> Self {
        Self {
            escalation_log: Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    /// Gets escalation log
    pub fn get_escalation_log(&self) -> ProtocolResult<Vec<Disagreement>> {
        self.escalation_log
            .lock()
            .map(|log| log.clone())
            .map_err(|e| {
                ProtocolError::DisagreementError(format!("Failed to access escalation log: {}", e))
            })
    }
}

impl Default for DefaultDisagreementEscalator {
    fn default() -> Self {
        Self::new()
    }
}

impl DisagreementEscalator for DefaultDisagreementEscalator {
    fn escalate_to_developer(&self, disagreement: &Disagreement) -> ProtocolResult<()> {
        // Log the escalation
        self.escalation_log
            .lock()
            .map_err(|e| {
                ProtocolError::DisagreementError(format!("Failed to lock escalation log: {}", e))
            })?
            .push(disagreement.clone());

        // In a real implementation, this would send a notification to the developer
        // For now, we just log it
        eprintln!(
            "ESCALATION: Disagreement {} for request {} - Severity: {:?}",
            disagreement.id, disagreement.request_id, disagreement.severity
        );

        Ok(())
    }

    fn requires_escalation(&self, disagreement: &Disagreement) -> bool {
        // Escalate critical and high severity disagreements
        matches!(
            disagreement.severity,
            DisagreementSeverity::Critical | DisagreementSeverity::High
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disagreement_creation() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::High,
        );

        assert_eq!(disagreement.id, "dis-1");
        assert_eq!(disagreement.request_id, "req-1");
        assert_eq!(disagreement.severity, DisagreementSeverity::High);
        assert_eq!(disagreement.resolution_status, ResolutionStatus::Pending);
    }

    #[test]
    fn test_disagreement_approve() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::High,
        )
        .approve("Use AI recommendation".to_string());

        assert_eq!(disagreement.resolution_status, ResolutionStatus::Approved);
        assert_eq!(
            disagreement.developer_decision,
            Some("Use AI recommendation".to_string())
        );
    }

    #[test]
    fn test_disagreement_reject() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::High,
        )
        .reject("Use automation result".to_string());

        assert_eq!(disagreement.resolution_status, ResolutionStatus::Rejected);
        assert_eq!(
            disagreement.developer_decision,
            Some("Use automation result".to_string())
        );
    }

    #[test]
    fn test_disagreement_escalate() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::Critical,
        )
        .escalate();

        assert_eq!(disagreement.resolution_status, ResolutionStatus::Escalated);
    }

    #[test]
    fn test_detector_identical_strings() {
        let detector = DefaultDisagreementDetector::new();
        let result = detector.detect_disagreement("req-1", "same content", "same content");

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_detector_similar_strings() {
        let detector = DefaultDisagreementDetector::new();
        let result = detector.detect_disagreement(
            "req-1",
            "The quick brown fox jumps over the lazy dog",
            "The quick brown fox jumps over the lazy dog",
        );

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_detector_different_strings() {
        let detector = DefaultDisagreementDetector::new();
        let result = detector.detect_disagreement(
            "req-1",
            "AI recommendation: use approach A",
            "Automation result: use approach B",
        );

        assert!(result.is_ok());
        let disagreement = result.unwrap();
        assert!(disagreement.is_some());
        let dis = disagreement.unwrap();
        assert_eq!(dis.request_id, "req-1");
        assert!(!dis.id.is_empty());
    }

    #[test]
    fn test_detector_severity_classification() {
        let detector = DefaultDisagreementDetector::new();

        let critical = detector.classify_severity("critical error in code generation");
        assert_eq!(critical, DisagreementSeverity::Critical);

        let high = detector.classify_severity("warning: significant difference detected");
        assert_eq!(high, DisagreementSeverity::High);

        let medium = detector.classify_severity("minor formatting difference");
        assert_eq!(medium, DisagreementSeverity::Medium);

        let small = detector.classify_severity("small variation in output");
        assert_eq!(small, DisagreementSeverity::Medium);

        let low = detector.classify_severity("some other difference");
        assert_eq!(low, DisagreementSeverity::Low);
    }

    #[test]
    fn test_escalator_escalate_to_developer() {
        let escalator = DefaultDisagreementEscalator::new();
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::Critical,
        );

        let result = escalator.escalate_to_developer(&disagreement);
        assert!(result.is_ok());

        let log = escalator.get_escalation_log().unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].id, "dis-1");
    }

    #[test]
    fn test_escalator_requires_escalation() {
        let escalator = DefaultDisagreementEscalator::new();

        let critical = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::Critical,
        );
        assert!(escalator.requires_escalation(&critical));

        let high = Disagreement::new(
            "dis-2".to_string(),
            "req-2".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::High,
        );
        assert!(escalator.requires_escalation(&high));

        let medium = Disagreement::new(
            "dis-3".to_string(),
            "req-3".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::Medium,
        );
        assert!(!escalator.requires_escalation(&medium));

        let low = Disagreement::new(
            "dis-4".to_string(),
            "req-4".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::Low,
        );
        assert!(!escalator.requires_escalation(&low));
    }

    #[test]
    fn test_detector_levenshtein_distance() {
        let detector = DefaultDisagreementDetector::new();

        let distance = detector.levenshtein_distance("kitten", "sitting");
        assert_eq!(distance, 3);

        let distance = detector.levenshtein_distance("", "abc");
        assert_eq!(distance, 3);

        let distance = detector.levenshtein_distance("abc", "");
        assert_eq!(distance, 3);

        let distance = detector.levenshtein_distance("abc", "abc");
        assert_eq!(distance, 0);
    }

    #[test]
    fn test_detector_similarity_calculation() {
        let detector = DefaultDisagreementDetector::new();

        let similarity = detector.calculate_similarity("hello", "hello");
        assert_eq!(similarity, 1.0);

        let similarity = detector.calculate_similarity("", "");
        assert_eq!(similarity, 1.0);

        let similarity = detector.calculate_similarity("abc", "");
        assert_eq!(similarity, 0.0);

        let similarity = detector.calculate_similarity("", "abc");
        assert_eq!(similarity, 0.0);
    }
}
