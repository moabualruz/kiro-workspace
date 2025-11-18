//! Project metadata store implementation
//!
//! Provides project-specific metadata operations including CRUD operations,
//! inheritance for grouped projects, and metadata normalization.

use crate::metadata::error::{MetadataError, MetadataResult};
use crate::metadata::store::MetadataStore;
use crate::metadata::versioning::VersionedMetadata;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
#[cfg(test)]
use serde_json::json;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Project metadata with inheritance support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    /// Project ID
    pub id: String,

    /// Project name
    pub name: String,

    /// Project description
    pub description: Option<String>,

    /// Parent project ID (for grouped projects)
    pub parent_id: Option<String>,

    /// Product suite ID
    pub product_id: Option<String>,

    /// Technology stack
    pub technology_stack: Option<String>,

    /// Architecture type
    pub architecture: Option<String>,

    /// Project namespace
    pub namespace: String,

    /// Project license
    pub license: String,

    /// Entities
    #[serde(default)]
    pub entities: Vec<Value>,

    /// Events
    #[serde(default)]
    pub events: Vec<Value>,

    /// APIs
    #[serde(default)]
    pub apis: Vec<Value>,

    /// Integrations
    #[serde(default)]
    pub integrations: Vec<Value>,

    /// Compliance requirements
    #[serde(default)]
    pub compliance_requirements: Vec<String>,

    /// Non-functional requirements
    #[serde(default)]
    pub non_functional_requirements: HashMap<String, String>,

    /// Applied templates
    #[serde(default)]
    pub applied_templates: Vec<TemplateApplication>,

    /// Applied boilerplates
    #[serde(default)]
    pub applied_boilerplates: Vec<BoilerplateApplication>,

    /// Custom metadata
    #[serde(default)]
    pub metadata: HashMap<String, Value>,
}

/// Template application record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateApplication {
    /// Template ID
    pub template_id: String,

    /// Template version
    pub version: String,

    /// Applied timestamp
    pub applied_at: String,

    /// Applied by (user/system)
    pub applied_by: String,
}

/// Boilerplate application record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateApplication {
    /// Boilerplate ID
    pub boilerplate_id: String,

    /// Boilerplate version
    pub version: String,

    /// Applied timestamp
    pub applied_at: String,

    /// Applied by (user/system)
    pub applied_by: String,
}

impl ProjectMetadata {
    /// Create new project metadata
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        namespace: impl Into<String>,
    ) -> Self {
        ProjectMetadata {
            id: id.into(),
            name: name.into(),
            description: None,
            parent_id: None,
            product_id: None,
            technology_stack: None,
            architecture: None,
            namespace: namespace.into(),
            license: "MIT".to_string(),
            entities: Vec::new(),
            events: Vec::new(),
            apis: Vec::new(),
            integrations: Vec::new(),
            compliance_requirements: Vec::new(),
            non_functional_requirements: HashMap::new(),
            applied_templates: Vec::new(),
            applied_boilerplates: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Validate project metadata
    pub fn validate(&self) -> MetadataResult<()> {
        if self.id.is_empty() {
            return Err(MetadataError::invalid("Project ID cannot be empty"));
        }

        if self.name.is_empty() {
            return Err(MetadataError::invalid("Project name cannot be empty"));
        }

        if self.namespace.is_empty() {
            return Err(MetadataError::invalid("Project namespace cannot be empty"));
        }

        if self.license.is_empty() {
            return Err(MetadataError::invalid("Project license cannot be empty"));
        }

        Ok(())
    }

    /// Convert to HashMap for storage
    fn to_map(&self) -> MetadataResult<HashMap<String, Value>> {
        let value = serde_json::to_value(self)?;
        if let Value::Object(map) = value {
            Ok(map.into_iter().collect())
        } else {
            Err(MetadataError::invalid("Failed to convert metadata to map"))
        }
    }

    /// Convert from HashMap
    fn from_map(map: &HashMap<String, Value>) -> MetadataResult<Self> {
        let value = Value::Object(map.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
        serde_json::from_value(value).map_err(MetadataError::Json)
    }
}

/// Project metadata store with inheritance support
pub struct ProjectMetadataStore {
    /// Underlying metadata store
    store: Arc<RwLock<Box<dyn MetadataStore>>>,

    /// Metadata normalizer
    normalizer: Arc<MetadataNormalizer>,

    /// Inheritance cache
    inheritance_cache: Arc<RwLock<HashMap<String, ProjectMetadata>>>,
}

impl ProjectMetadataStore {
    /// Create a new project metadata store
    pub fn new(store: Box<dyn MetadataStore>) -> Self {
        ProjectMetadataStore {
            store: Arc::new(RwLock::new(store)),
            normalizer: Arc::new(MetadataNormalizer::new()),
            inheritance_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create project metadata
    pub fn create(&self, mut metadata: ProjectMetadata) -> MetadataResult<ProjectMetadata> {
        metadata.validate()?;
        self.normalizer.normalize(&mut metadata)?;

        let map = metadata.to_map()?;
        let versioned = VersionedMetadata::new(map);
        let mut store = self.store.write();
        store.write(&metadata.id, versioned)?;

        Ok(metadata)
    }

    /// Read project metadata
    pub fn read(&self, project_id: &str) -> MetadataResult<ProjectMetadata> {
        let store = self.store.read();
        let versioned = store.read(project_id)?;
        let metadata = ProjectMetadata::from_map(&versioned.content)?;
        metadata.validate()?;
        Ok(metadata)
    }

    /// Read project metadata with inheritance applied
    pub fn read_effective(&self, project_id: &str) -> MetadataResult<ProjectMetadata> {
        // Check cache first
        {
            let cache = self.inheritance_cache.read();
            if let Some(cached) = cache.get(project_id) {
                return Ok(cached.clone());
            }
        }

        let mut metadata = self.read(project_id)?;

        // If project has parent, merge parent metadata
        if let Some(parent_id) = &metadata.parent_id.clone() {
            let parent = self.read_effective(parent_id)?;
            metadata = self.merge_metadata(parent, metadata)?;
        }

        // Cache the result
        {
            let mut cache = self.inheritance_cache.write();
            cache.insert(project_id.to_string(), metadata.clone());
        }

        Ok(metadata)
    }

    /// Update project metadata
    pub fn update(
        &self,
        project_id: &str,
        mut metadata: ProjectMetadata,
    ) -> MetadataResult<ProjectMetadata> {
        metadata.validate()?;
        self.normalizer.normalize(&mut metadata)?;

        let map = metadata.to_map()?;
        let versioned = VersionedMetadata::new(map);
        let mut store = self.store.write();
        store.write(project_id, versioned)?;

        // Invalidate cache
        {
            let mut cache = self.inheritance_cache.write();
            cache.remove(project_id);
        }

        Ok(metadata)
    }

    /// Delete project metadata
    pub fn delete(&self, project_id: &str) -> MetadataResult<()> {
        let mut store = self.store.write();
        store.delete(project_id)?;

        // Invalidate cache
        {
            let mut cache = self.inheritance_cache.write();
            cache.remove(project_id);
        }

        Ok(())
    }

    /// List all projects
    pub fn list(&self) -> MetadataResult<Vec<ProjectMetadata>> {
        let store = self.store.read();
        let project_ids = store.list_projects()?;

        let mut projects = Vec::new();
        for project_id in project_ids {
            if let Ok(metadata) = self.read(&project_id) {
                projects.push(metadata);
            }
        }

        Ok(projects)
    }

    /// List projects in a product
    pub fn list_by_product(&self, product_id: &str) -> MetadataResult<Vec<ProjectMetadata>> {
        let projects = self.list()?;
        Ok(projects
            .into_iter()
            .filter(|p| p.product_id.as_deref() == Some(product_id))
            .collect())
    }

    /// Merge parent and child metadata
    fn merge_metadata(
        &self,
        parent: ProjectMetadata,
        child: ProjectMetadata,
    ) -> MetadataResult<ProjectMetadata> {
        Ok(ProjectMetadata {
            id: child.id,
            name: child.name,
            description: child.description.or(parent.description),
            parent_id: child.parent_id,
            product_id: child.product_id.or(parent.product_id),
            technology_stack: child.technology_stack.or(parent.technology_stack),
            architecture: child.architecture.or(parent.architecture),
            namespace: child.namespace,
            license: child.license,
            entities: self.merge_collections(&parent.entities, &child.entities)?,
            events: self.merge_collections(&parent.events, &child.events)?,
            apis: self.merge_collections(&parent.apis, &child.apis)?,
            integrations: self.merge_collections(&parent.integrations, &child.integrations)?,
            compliance_requirements: self.merge_string_vecs(
                &parent.compliance_requirements,
                &child.compliance_requirements,
            ),
            non_functional_requirements: self.merge_string_maps(
                &parent.non_functional_requirements,
                &child.non_functional_requirements,
            ),
            applied_templates: self
                .merge_template_applications(&parent.applied_templates, &child.applied_templates),
            applied_boilerplates: self.merge_boilerplate_applications(
                &parent.applied_boilerplates,
                &child.applied_boilerplates,
            ),
            metadata: self.merge_value_maps(&parent.metadata, &child.metadata),
        })
    }

    /// Merge collections (child overrides parent)
    fn merge_collections(&self, parent: &[Value], child: &[Value]) -> MetadataResult<Vec<Value>> {
        if !child.is_empty() {
            Ok(child.to_vec())
        } else {
            Ok(parent.to_vec())
        }
    }

    /// Merge string vectors (combine and deduplicate)
    fn merge_string_vecs(&self, parent: &[String], child: &[String]) -> Vec<String> {
        let mut combined: HashSet<String> = parent.iter().cloned().collect();
        for item in child {
            combined.insert(item.clone());
        }
        combined.into_iter().collect()
    }

    /// Merge string maps (child overrides parent)
    fn merge_string_maps(
        &self,
        parent: &HashMap<String, String>,
        child: &HashMap<String, String>,
    ) -> HashMap<String, String> {
        let mut merged = parent.clone();
        for (key, value) in child {
            merged.insert(key.clone(), value.clone());
        }
        merged
    }

    /// Merge value maps (child overrides parent)
    fn merge_value_maps(
        &self,
        parent: &HashMap<String, Value>,
        child: &HashMap<String, Value>,
    ) -> HashMap<String, Value> {
        let mut merged = parent.clone();
        for (key, value) in child {
            merged.insert(key.clone(), value.clone());
        }
        merged
    }

    /// Merge template applications (combine and deduplicate)
    fn merge_template_applications(
        &self,
        parent: &[TemplateApplication],
        child: &[TemplateApplication],
    ) -> Vec<TemplateApplication> {
        let mut combined = parent.to_vec();
        for app in child {
            if !combined.iter().any(|a| a.template_id == app.template_id) {
                combined.push(app.clone());
            }
        }
        combined
    }

    /// Merge boilerplate applications (combine and deduplicate)
    fn merge_boilerplate_applications(
        &self,
        parent: &[BoilerplateApplication],
        child: &[BoilerplateApplication],
    ) -> Vec<BoilerplateApplication> {
        let mut combined = parent.to_vec();
        for app in child {
            if !combined
                .iter()
                .any(|a| a.boilerplate_id == app.boilerplate_id)
            {
                combined.push(app.clone());
            }
        }
        combined
    }
}

/// Metadata normalizer for consistency and deduplication
pub struct MetadataNormalizer;

impl Default for MetadataNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

impl MetadataNormalizer {
    /// Create a new metadata normalizer
    pub fn new() -> Self {
        MetadataNormalizer
    }

    /// Normalize project metadata
    pub fn normalize(&self, metadata: &mut ProjectMetadata) -> MetadataResult<()> {
        self.deduplicate_entities(&mut metadata.entities)?;
        self.deduplicate_events(&mut metadata.events)?;
        self.deduplicate_apis(&mut metadata.apis)?;
        self.deduplicate_integrations(&mut metadata.integrations)?;
        self.deduplicate_compliance_requirements(&mut metadata.compliance_requirements)?;
        self.validate_consistency(metadata)?;
        self.check_referential_integrity(metadata)?;
        Ok(())
    }

    /// Deduplicate entities
    fn deduplicate_entities(&self, entities: &mut Vec<Value>) -> MetadataResult<()> {
        let mut seen = HashSet::new();
        entities.retain(|entity| {
            if let Some(name) = entity.get("name").and_then(|v| v.as_str()) {
                seen.insert(name.to_string())
            } else {
                true
            }
        });
        Ok(())
    }

    /// Deduplicate events
    fn deduplicate_events(&self, events: &mut Vec<Value>) -> MetadataResult<()> {
        let mut seen = HashSet::new();
        events.retain(|event| {
            if let Some(name) = event.get("name").and_then(|v| v.as_str()) {
                seen.insert(name.to_string())
            } else {
                true
            }
        });
        Ok(())
    }

    /// Deduplicate APIs
    fn deduplicate_apis(&self, apis: &mut Vec<Value>) -> MetadataResult<()> {
        let mut seen = HashSet::new();
        apis.retain(|api| {
            if let Some(name) = api.get("name").and_then(|v| v.as_str()) {
                seen.insert(name.to_string())
            } else {
                true
            }
        });
        Ok(())
    }

    /// Deduplicate integrations
    fn deduplicate_integrations(&self, integrations: &mut Vec<Value>) -> MetadataResult<()> {
        let mut seen = HashSet::new();
        integrations.retain(|integration| {
            if let Some(name) = integration.get("name").and_then(|v| v.as_str()) {
                seen.insert(name.to_string())
            } else {
                true
            }
        });
        Ok(())
    }

    /// Deduplicate compliance requirements
    fn deduplicate_compliance_requirements(
        &self,
        requirements: &mut Vec<String>,
    ) -> MetadataResult<()> {
        let seen: HashSet<_> = requirements.iter().cloned().collect();
        *requirements = seen.into_iter().collect();
        Ok(())
    }

    /// Validate consistency between related fields
    fn validate_consistency(&self, metadata: &ProjectMetadata) -> MetadataResult<()> {
        // Validate that all entities have names
        for entity in &metadata.entities {
            if entity.get("name").is_none() {
                return Err(MetadataError::invalid("Entity must have a name"));
            }
        }

        // Validate that all events have names
        for event in &metadata.events {
            if event.get("name").is_none() {
                return Err(MetadataError::invalid("Event must have a name"));
            }
        }

        // Validate that all APIs have names
        for api in &metadata.apis {
            if api.get("name").is_none() {
                return Err(MetadataError::invalid("API must have a name"));
            }
        }

        Ok(())
    }

    /// Check referential integrity
    fn check_referential_integrity(&self, metadata: &ProjectMetadata) -> MetadataResult<()> {
        // Collect all entity names
        let entity_names: HashSet<String> = metadata
            .entities
            .iter()
            .filter_map(|e| {
                e.get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .collect();

        // Check that all relationships reference valid entities
        for entity in &metadata.entities {
            if let Some(relationships) = entity.get("relationships").and_then(|v| v.as_array()) {
                for rel in relationships {
                    if let Some(target) = rel.get("target_entity").and_then(|v| v.as_str()) {
                        if !entity_names.contains(target) {
                            return Err(MetadataError::invalid(format!(
                                "Relationship references non-existent entity: {}",
                                target
                            )));
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_metadata_creation() {
        let metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");
        assert_eq!(metadata.id, "proj-1");
        assert_eq!(metadata.name, "Test Project");
        assert_eq!(metadata.namespace, "com.test.project");
        assert!(metadata.validate().is_ok());
    }

    #[test]
    fn test_project_metadata_validation() {
        let mut metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");
        metadata.id = String::new();
        assert!(metadata.validate().is_err());
    }

    #[test]
    fn test_metadata_normalizer_deduplication() {
        let normalizer = MetadataNormalizer::new();
        let mut metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");

        metadata.entities = vec![
            json!({"name": "User"}),
            json!({"name": "User"}),
            json!({"name": "Order"}),
        ];

        assert!(normalizer.normalize(&mut metadata).is_ok());
        assert_eq!(metadata.entities.len(), 2);
    }

    #[test]
    fn test_metadata_normalizer_compliance_deduplication() {
        let normalizer = MetadataNormalizer::new();
        let mut metadata = ProjectMetadata::new("proj-1", "Test Project", "com.test.project");

        metadata.compliance_requirements = vec![
            "HIPAA".to_string(),
            "HIPAA".to_string(),
            "PCI-DSS".to_string(),
        ];

        assert!(normalizer.normalize(&mut metadata).is_ok());
        assert_eq!(metadata.compliance_requirements.len(), 2);
    }
}
