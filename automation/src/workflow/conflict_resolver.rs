use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::regeneration::{ConflictResolutionStrategy, RegenerationConflict};

/// Conflict resolution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictResolution {
    /// Original conflict
    pub conflict: RegenerationConflict,
    /// Resolution strategy used
    pub strategy: ConflictResolutionStrategy,
    /// Resolution decision
    pub decision: ResolutionDecision,
    /// Rationale for resolution
    pub rationale: String,
}

/// Resolution decision enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionDecision {
    /// Use current version
    UseCurrent,
    /// Use generated version
    UseGenerated,
    /// Merge both versions
    Merge,
    /// Manual resolution required
    Manual,
    /// Rollback to previous
    Rollback,
}

impl std::fmt::Display for ResolutionDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResolutionDecision::UseCurrent => write!(f, "UseCurrent"),
            ResolutionDecision::UseGenerated => write!(f, "UseGenerated"),
            ResolutionDecision::Merge => write!(f, "Merge"),
            ResolutionDecision::Manual => write!(f, "Manual"),
            ResolutionDecision::Rollback => write!(f, "Rollback"),
        }
    }
}

/// Conflict resolver for regeneration operations
#[derive(Debug, Clone)]
pub struct ConflictResolver {
    /// Resolution strategy
    strategy: ConflictResolutionStrategy,
    /// Precedence rules
    precedence_rules: HashMap<String, u32>,
    /// Manual resolutions (for manual strategy)
    manual_resolutions: HashMap<String, ResolutionDecision>,
}

impl ConflictResolver {
    /// Create new conflict resolver
    pub fn new(strategy: ConflictResolutionStrategy) -> Self {
        ConflictResolver {
            strategy,
            precedence_rules: HashMap::new(),
            manual_resolutions: HashMap::new(),
        }
    }

    /// Add precedence rule
    pub fn add_precedence_rule(mut self, rule_id: String, priority: u32) -> Self {
        self.precedence_rules.insert(rule_id, priority);
        self
    }

    /// Add manual resolution
    pub fn add_manual_resolution(
        mut self,
        conflict_id: String,
        decision: ResolutionDecision,
    ) -> Self {
        self.manual_resolutions.insert(conflict_id, decision);
        self
    }

    /// Resolve conflict
    pub fn resolve(&self, conflict: RegenerationConflict) -> ConflictResolution {
        let decision = match self.strategy {
            ConflictResolutionStrategy::AutomaticMerge => self.resolve_automatic_merge(&conflict),
            ConflictResolutionStrategy::PrecedenceBased => self.resolve_precedence_based(&conflict),
            ConflictResolutionStrategy::Manual => self.resolve_manual(&conflict),
            ConflictResolutionStrategy::Rollback => ResolutionDecision::Rollback,
        };

        let rationale = self.get_rationale(&conflict, &decision);

        ConflictResolution {
            conflict,
            strategy: self.strategy,
            decision,
            rationale,
        }
    }

    /// Resolve using automatic merge strategy
    fn resolve_automatic_merge(&self, conflict: &RegenerationConflict) -> ResolutionDecision {
        match conflict {
            RegenerationConflict::MetadataConflict { .. } => {
                // For metadata conflicts, prefer generated version
                ResolutionDecision::UseGenerated
            }
            RegenerationConflict::CodeConflict { .. } => {
                // For code conflicts, require manual resolution
                ResolutionDecision::Manual
            }
            RegenerationConflict::TemplateConflict { .. } => {
                // For template conflicts, require manual resolution
                ResolutionDecision::Manual
            }
            RegenerationConflict::RuleConflict { .. } => {
                // For rule conflicts, require manual resolution
                ResolutionDecision::Manual
            }
        }
    }

    /// Resolve using precedence-based strategy
    fn resolve_precedence_based(&self, conflict: &RegenerationConflict) -> ResolutionDecision {
        match conflict {
            RegenerationConflict::RuleConflict {
                rule_id,
                conflicting_rule,
                ..
            } => {
                let rule_priority = self.precedence_rules.get(rule_id).copied().unwrap_or(0);
                let conflicting_priority = self
                    .precedence_rules
                    .get(conflicting_rule)
                    .copied()
                    .unwrap_or(0);

                if rule_priority > conflicting_priority {
                    ResolutionDecision::UseCurrent
                } else if conflicting_priority > rule_priority {
                    ResolutionDecision::UseGenerated
                } else {
                    ResolutionDecision::Manual
                }
            }
            _ => {
                // For non-rule conflicts, prefer generated version
                ResolutionDecision::UseGenerated
            }
        }
    }

    /// Resolve using manual strategy
    fn resolve_manual(&self, conflict: &RegenerationConflict) -> ResolutionDecision {
        let conflict_id = self.get_conflict_id(conflict);
        self.manual_resolutions
            .get(&conflict_id)
            .copied()
            .unwrap_or(ResolutionDecision::Manual)
    }

    /// Get conflict ID for lookup
    fn get_conflict_id(&self, conflict: &RegenerationConflict) -> String {
        match conflict {
            RegenerationConflict::MetadataConflict { entity, field, .. } => {
                format!("metadata:{}:{}", entity, field)
            }
            RegenerationConflict::CodeConflict {
                file, line_number, ..
            } => {
                format!("code:{}:{}", file, line_number)
            }
            RegenerationConflict::TemplateConflict { file, .. } => {
                format!("template:{}", file)
            }
            RegenerationConflict::RuleConflict { rule_id, .. } => {
                format!("rule:{}", rule_id)
            }
        }
    }

    /// Get rationale for resolution
    fn get_rationale(
        &self,
        conflict: &RegenerationConflict,
        decision: &ResolutionDecision,
    ) -> String {
        match (conflict, decision) {
            (_, ResolutionDecision::UseCurrent) => {
                "Keeping current version based on resolution strategy".to_string()
            }
            (_, ResolutionDecision::UseGenerated) => {
                "Using generated version based on resolution strategy".to_string()
            }
            (_, ResolutionDecision::Merge) => {
                "Merging both versions based on resolution strategy".to_string()
            }
            (_, ResolutionDecision::Manual) => {
                "Manual resolution required for this conflict".to_string()
            }
            (_, ResolutionDecision::Rollback) => {
                "Rolling back to previous state due to unresolvable conflict".to_string()
            }
        }
    }

    /// Resolve multiple conflicts
    pub fn resolve_all(&self, conflicts: Vec<RegenerationConflict>) -> Vec<ConflictResolution> {
        conflicts.into_iter().map(|c| self.resolve(c)).collect()
    }

    /// Check if all conflicts are resolved
    pub fn all_resolved(&self, resolutions: &[ConflictResolution]) -> bool {
        resolutions
            .iter()
            .all(|r| r.decision != ResolutionDecision::Manual)
    }

    /// Get unresolved conflicts
    pub fn get_unresolved<'a>(
        &self,
        resolutions: &'a [ConflictResolution],
    ) -> Vec<&'a ConflictResolution> {
        resolutions
            .iter()
            .filter(|r| r.decision == ResolutionDecision::Manual)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conflict_resolver_creation() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::PrecedenceBased);
        assert_eq!(
            resolver.strategy,
            ConflictResolutionStrategy::PrecedenceBased
        );
    }

    #[test]
    fn test_automatic_merge_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::AutomaticMerge);
        let conflict = RegenerationConflict::MetadataConflict {
            entity: "User".to_string(),
            field: "email".to_string(),
            current: "string".to_string(),
            new: "email".to_string(),
        };

        let resolution = resolver.resolve(conflict);
        assert_eq!(resolution.decision, ResolutionDecision::UseGenerated);
    }

    #[test]
    fn test_precedence_based_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::PrecedenceBased)
            .add_precedence_rule("rule1".to_string(), 10)
            .add_precedence_rule("rule2".to_string(), 5);

        let conflict = RegenerationConflict::RuleConflict {
            rule_id: "rule1".to_string(),
            conflicting_rule: "rule2".to_string(),
            description: "test conflict".to_string(),
        };

        let resolution = resolver.resolve(conflict);
        assert_eq!(resolution.decision, ResolutionDecision::UseCurrent);
    }

    #[test]
    fn test_manual_strategy() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::Manual)
            .add_manual_resolution(
                "metadata:User:email".to_string(),
                ResolutionDecision::UseGenerated,
            );

        let conflict = RegenerationConflict::MetadataConflict {
            entity: "User".to_string(),
            field: "email".to_string(),
            current: "string".to_string(),
            new: "email".to_string(),
        };

        let resolution = resolver.resolve(conflict);
        assert_eq!(resolution.decision, ResolutionDecision::UseGenerated);
    }

    #[test]
    fn test_resolve_all() {
        let resolver = ConflictResolver::new(ConflictResolutionStrategy::AutomaticMerge);
        let conflicts = vec![
            RegenerationConflict::MetadataConflict {
                entity: "User".to_string(),
                field: "email".to_string(),
                current: "string".to_string(),
                new: "email".to_string(),
            },
            RegenerationConflict::MetadataConflict {
                entity: "User".to_string(),
                field: "name".to_string(),
                current: "string".to_string(),
                new: "string".to_string(),
            },
        ];

        let resolutions = resolver.resolve_all(conflicts);
        assert_eq!(resolutions.len(), 2);
    }
}
