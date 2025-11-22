use crate::infrastructure::metadata::schema::ProjectMetadataSchema;

use super::regeneration::RegenerationConflict;

/// Conflict detector for regeneration operations
#[derive(Debug, Clone)]
pub struct ConflictDetector {
    /// Current project metadata
    current_metadata: ProjectMetadataSchema,
    /// Previous project metadata (for comparison)
    previous_metadata: Option<ProjectMetadataSchema>,
    /// Generated metadata (new version)
    generated_metadata: ProjectMetadataSchema,
}

impl ConflictDetector {
    /// Create new conflict detector
    pub fn new(
        current_metadata: ProjectMetadataSchema,
        generated_metadata: ProjectMetadataSchema,
    ) -> Self {
        ConflictDetector {
            current_metadata,
            previous_metadata: None,
            generated_metadata,
        }
    }

    /// Set previous metadata for three-way merge
    pub fn with_previous_metadata(mut self, previous_metadata: ProjectMetadataSchema) -> Self {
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

        // Check for name conflicts
        if self.current_metadata.name != self.generated_metadata.name {
            conflicts.push(RegenerationConflict::MetadataConflict {
                entity: "metadata".to_string(),
                field: "name".to_string(),
                current: self.current_metadata.name.clone(),
                new: self.generated_metadata.name.clone(),
            });
        }

        // Check for description conflicts
        if self.current_metadata.description != self.generated_metadata.description {
            conflicts.push(RegenerationConflict::MetadataConflict {
                entity: "metadata".to_string(),
                field: "description".to_string(),
                current: self
                    .current_metadata
                    .description
                    .clone()
                    .unwrap_or_default(),
                new: self
                    .generated_metadata
                    .description
                    .clone()
                    .unwrap_or_default(),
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
            let current_changed = self.current_metadata.name != previous.name
                || self.current_metadata.description != previous.description;
            // Check if generated differs from previous
            let generated_changed = self.generated_metadata.name != previous.name
                || self.generated_metadata.description != previous.description;

            // If both changed, we have a potential conflict
            if current_changed && generated_changed {
                // Check if changes are compatible
                if self.current_metadata.name != self.generated_metadata.name {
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
