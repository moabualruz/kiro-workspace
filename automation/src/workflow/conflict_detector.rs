use crate::metadata::project_store::ProjectMetadata;
use std::collections::HashSet;

use super::regeneration::RegenerationConflict;

/// Conflict detector for regeneration operations
#[derive(Debug, Clone)]
pub struct ConflictDetector {
    /// Current project metadata
    current_metadata: ProjectMetadata,
    /// Previous project metadata (for comparison)
    previous_metadata: Option<ProjectMetadata>,
    /// Generated metadata (new version)
    generated_metadata: ProjectMetadata,
}

impl ConflictDetector {
    /// Create new conflict detector
    pub fn new(current_metadata: ProjectMetadata, generated_metadata: ProjectMetadata) -> Self {
        ConflictDetector {
            current_metadata,
            previous_metadata: None,
            generated_metadata,
        }
    }

    /// Set previous metadata for three-way merge
    pub fn with_previous_metadata(mut self, previous_metadata: ProjectMetadata) -> Self {
        self.previous_metadata = Some(previous_metadata);
        self
    }

    /// Detect all conflicts
    pub fn detect_conflicts(&self) -> Vec<RegenerationConflict> {
        let mut conflicts = Vec::new();

        // Detect metadata conflicts
        conflicts.extend(self.detect_metadata_conflicts());

        // Detect entity conflicts
        conflicts.extend(self.detect_entity_conflicts());

        // Detect API conflicts
        conflicts.extend(self.detect_api_conflicts());

        // Detect event conflicts
        conflicts.extend(self.detect_event_conflicts());

        conflicts
    }

    /// Detect metadata conflicts
    fn detect_metadata_conflicts(&self) -> Vec<RegenerationConflict> {
        let mut conflicts = Vec::new();

        // Check for namespace conflicts
        if self.current_metadata.namespace != self.generated_metadata.namespace {
            conflicts.push(RegenerationConflict::MetadataConflict {
                entity: "metadata".to_string(),
                field: "namespace".to_string(),
                current: self.current_metadata.namespace.clone(),
                new: self.generated_metadata.namespace.clone(),
            });
        }

        // Check for license conflicts
        if self.current_metadata.license != self.generated_metadata.license {
            conflicts.push(RegenerationConflict::MetadataConflict {
                entity: "metadata".to_string(),
                field: "license".to_string(),
                current: self.current_metadata.license.clone(),
                new: self.generated_metadata.license.clone(),
            });
        }

        conflicts
    }

    /// Detect entity conflicts
    fn detect_entity_conflicts(&self) -> Vec<RegenerationConflict> {
        let mut conflicts = Vec::new();

        // Get entity counts
        let current_count = self.current_metadata.entities.len();
        let generated_count = self.generated_metadata.entities.len();

        // Check for entity count changes
        if current_count != generated_count {
            conflicts.push(RegenerationConflict::MetadataConflict {
                entity: "entities".to_string(),
                field: "count".to_string(),
                current: current_count.to_string(),
                new: generated_count.to_string(),
            });
        }

        conflicts
    }

    /// Detect API conflicts
    fn detect_api_conflicts(&self) -> Vec<RegenerationConflict> {
        let mut conflicts = Vec::new();

        // Get API counts
        let current_count = self.current_metadata.apis.len();
        let generated_count = self.generated_metadata.apis.len();

        // Check for API count changes
        if current_count != generated_count {
            conflicts.push(RegenerationConflict::MetadataConflict {
                entity: "apis".to_string(),
                field: "count".to_string(),
                current: current_count.to_string(),
                new: generated_count.to_string(),
            });
        }

        conflicts
    }

    /// Detect event conflicts
    fn detect_event_conflicts(&self) -> Vec<RegenerationConflict> {
        let mut conflicts = Vec::new();

        // Get event counts
        let current_count = self.current_metadata.events.len();
        let generated_count = self.generated_metadata.events.len();

        // Check for event count changes
        if current_count != generated_count {
            conflicts.push(RegenerationConflict::MetadataConflict {
                entity: "events".to_string(),
                field: "count".to_string(),
                current: current_count.to_string(),
                new: generated_count.to_string(),
            });
        }

        conflicts
    }

    /// Detect three-way merge conflicts
    pub fn detect_three_way_conflicts(&self) -> Vec<RegenerationConflict> {
        let mut conflicts = Vec::new();

        if let Some(previous) = &self.previous_metadata {
            // Check if current differs from previous
            let current_changed = self.current_metadata.id != previous.id
                || self.current_metadata.namespace != previous.namespace;
            // Check if generated differs from previous
            let generated_changed = self.generated_metadata.id != previous.id
                || self.generated_metadata.namespace != previous.namespace;

            // If both changed, we have a potential conflict
            if current_changed && generated_changed {
                // Check if changes are compatible
                if self.current_metadata.namespace != self.generated_metadata.namespace {
                    conflicts.push(RegenerationConflict::MetadataConflict {
                        entity: "metadata".to_string(),
                        field: "three_way_merge".to_string(),
                        current: "modified".to_string(),
                        new: "modified".to_string(),
                    });
                }
            }
        }

        conflicts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conflict_detector_creation() {
        let current = ProjectMetadata::new("proj1", "Project 1", "com.example");
        let generated = ProjectMetadata::new("proj2", "Project 2", "com.example");
        let detector = ConflictDetector::new(current, generated);
        assert_eq!(detector.detect_conflicts().len(), 0);
    }

    #[test]
    fn test_detect_version_conflict() {
        let mut current = ProjectMetadata::new("proj1", "Project 1", "com.example");
        let mut generated = ProjectMetadata::new("proj2", "Project 2", "com.example");
        current
            .metadata
            .insert("version".to_string(), serde_json::json!("1.0.0"));
        generated
            .metadata
            .insert("version".to_string(), serde_json::json!("1.1.0"));

        let detector = ConflictDetector::new(current, generated);
        let conflicts = detector.detect_conflicts();
        assert!(!conflicts.is_empty());
    }
}
