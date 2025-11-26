#![allow(clippy::needless_range_loop)]

//! Disagreement detection and resolution for AI-Automation Protocol

use crate::infrastructure::protocol::error::{ProtocolError, ProtocolResult};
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

        for (i, row) in matrix.iter_mut().enumerate().take(len1 + 1) {
            row[0] = i;
        }
        for (j, col) in matrix[0].iter_mut().enumerate().take(len2 + 1) {
            *col = j;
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
            .map(|log| log.to_vec())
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
