use crate::infrastructure::metadata::schema::ProjectMetadataSchema;
use std::collections::HashMap;
use uuid::Uuid;

use super::conflict_detector::ConflictDetector;
use super::conflict_resolver::{ConflictResolver, ResolutionDecision};
use super::regeneration::{RegenerationConflict, RegenerationRequest, RegenerationResult};

/// Safe regeneration engine
#[derive(Debug, Clone)]
pub struct SafeRegenerationEngine {
    /// Project ID
    #[allow(dead_code)]
    project_id: String,
    /// Current metadata
    current_metadata: ProjectMetadataSchema,
    /// Previous metadata (for snapshots)
    previous_metadata: Option<ProjectMetadataSchema>,
}

impl SafeRegenerationEngine {
    /// Create new safe regeneration engine
    pub fn new(project_id: String, current_metadata: ProjectMetadataSchema) -> Self {
        SafeRegenerationEngine {
            project_id,
            current_metadata,
            previous_metadata: None,
        }
    }

    /// Set previous metadata (from snapshot)
    pub fn with_previous_metadata(mut self, previous_metadata: ProjectMetadataSchema) -> Self {
        self.previous_metadata = Some(previous_metadata);
        self
    }

    /// Validate metadata completeness
    pub fn validate_metadata_completeness(&self) -> Result<(), String> {
        // Check required fields
        if self.current_metadata.name.is_empty() {
            return Err("Project name is required".to_string());
        }

        // Check for at least one entity or API
        if self.current_metadata.entities.is_empty()
            && self.current_metadata.apis.is_empty()
            && self.current_metadata.events.is_empty()
        {
            return Err("At least one entity, API, or event is required".to_string());
        }

        Ok(())
    }

    /// Check for conflicts
    pub fn check_for_conflicts(
        &self,
        generated_metadata: &ProjectMetadataSchema,
    ) -> Vec<RegenerationConflict> {
        let mut detector =
            ConflictDetector::new(self.current_metadata.clone(), generated_metadata.clone());

        if let Some(previous) = &self.previous_metadata {
            detector = detector.with_previous_metadata(previous.clone());
        }

        detector.detect_conflicts()
    }

    /// Verify compliance
    pub fn verify_compliance(
        &self,
        generated_metadata: &ProjectMetadataSchema,
    ) -> Result<(), String> {
        // Check name consistency
        if self.current_metadata.name != generated_metadata.name {
            return Err("Project name changed during regeneration".to_string());
        }

        // Check description consistency
        if self.current_metadata.description != generated_metadata.description {
            return Err("Project description changed during regeneration".to_string());
        }

        Ok(())
    }

    /// Create snapshot before regeneration
    pub fn create_snapshot(&self) -> ProjectMetadataSchema {
        self.current_metadata.clone()
    }

    /// Perform safe regeneration
    pub fn regenerate_safely(
        &self,
        request: &RegenerationRequest,
        generated_metadata: ProjectMetadataSchema,
    ) -> Result<RegenerationResult, String> {
        let mut result = RegenerationResult::new();

        // Step 1: Create snapshot if requested
        if request.create_snapshot {
            let _snapshot = self.create_snapshot();
            result.transaction_id = Some(format!("txn-{}", Uuid::new_v4()));
        }

        // Step 2: Validate metadata completeness
        self.validate_metadata_completeness()?;

        // Step 3: Detect conflicts
        let conflicts = self.check_for_conflicts(&generated_metadata);
        result = conflicts
            .into_iter()
            .fold(result, |acc, conflict| acc.add_conflict(conflict));

        // Step 4: Resolve conflicts
        if !result.conflicts.is_empty() {
            let resolver = ConflictResolver::new(request.resolution_strategy);
            let resolutions = resolver.resolve_all(result.conflicts.clone());

            result =
                resolutions
                    .into_iter()
                    .fold(result, |acc, resolution| match resolution.decision {
                        ResolutionDecision::Manual => {
                            acc.add_unresolved_conflict(resolution.conflict)
                        },
                        _ => acc.add_resolved_conflict(
                            resolution.conflict,
                            resolution.decision.to_string(),
                        ),
                    });
        }

        // Step 5: Check if we can proceed
        if result.has_unresolved_conflicts() && !request.auto_resolve {
            return Err("Unresolved conflicts detected".to_string());
        }

        // Step 6: Verify compliance
        self.verify_compliance(&generated_metadata)?;

        // Step 7: Update metadata
        // (In real implementation, this would update the actual metadata store)

        // Step 8: Create audit trail entry
        // (In real implementation, this would create an audit entry)

        result.is_successful = true;
        Ok(result)
    }

    /// Validate generated code
    pub fn validate_generated_code(&self, generated_files: &[String]) -> Result<(), String> {
        if generated_files.is_empty() {
            return Err("No files were generated".to_string());
        }

        // Check for required files
        const REQUIRED_PATTERNS: &[&str] = &["src/", "tests/", "Cargo.toml"];
        let has_required = REQUIRED_PATTERNS
            .iter()
            .any(|pattern| generated_files.iter().any(|f| f.contains(pattern)));

        if !has_required {
            return Err("Generated files missing required structure".to_string());
        }

        Ok(())
    }

    /// Compare with previous version
    pub fn compare_with_previous(
        &self,
        generated_metadata: &ProjectMetadataSchema,
    ) -> HashMap<String, String> {
        let mut changes = HashMap::new();

        // Compare names
        if self.current_metadata.name != generated_metadata.name {
            changes.insert(
                "name".to_string(),
                format!(
                    "{} -> {}",
                    self.current_metadata.name, generated_metadata.name
                ),
            );
        }

        // Compare entity counts
        let current_entity_count = self.current_metadata.entities.len();
        let generated_entity_count = generated_metadata.entities.len();
        if current_entity_count != generated_entity_count {
            changes.insert(
                "entities".to_string(),
                format!("{} -> {}", current_entity_count, generated_entity_count),
            );
        }

        // Compare API counts
        let current_api_count = self.current_metadata.apis.len();
        let generated_api_count = generated_metadata.apis.len();
        if current_api_count != generated_api_count {
            changes.insert(
                "apis".to_string(),
                format!("{} -> {}", current_api_count, generated_api_count),
            );
        }

        // Compare event counts
        let current_event_count = self.current_metadata.events.len();
        let generated_event_count = generated_metadata.events.len();
        if current_event_count != generated_event_count {
            changes.insert(
                "events".to_string(),
                format!("{} -> {}", current_event_count, generated_event_count),
            );
        }

        changes
    }
}
