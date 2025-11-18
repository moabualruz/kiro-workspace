//! Workspace initialization module
//!
//! Handles initialization of new workspaces including directory structure creation,
//! default governance document generation, metadata initialization, and versioning.

use super::error::{CoreError, CoreResult};
use super::workspace::{WorkspaceIdentity, WorkspaceType};
use crate::storage::FileSystem;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Workspace initialization configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializationConfig {
    /// Workspace name
    pub workspace_name: String,
    /// Workspace type
    pub workspace_type: WorkspaceType,
    /// Organization name (for commercial workspaces)
    pub organization: Option<String>,
    /// Community name (for open-source workspaces)
    pub community: Option<String>,
    /// Root directory for workspace
    pub root_dir: PathBuf,
}

impl InitializationConfig {
    /// Create a new initialization configuration
    pub fn new(
        workspace_name: impl Into<String>,
        workspace_type: WorkspaceType,
        root_dir: impl Into<PathBuf>,
    ) -> Self {
        InitializationConfig {
            workspace_name: workspace_name.into(),
            workspace_type,
            organization: None,
            community: None,
            root_dir: root_dir.into(),
        }
    }

    /// Set organization for commercial workspace
    pub fn with_organization(mut self, org: impl Into<String>) -> Self {
        self.organization = Some(org.into());
        self
    }

    /// Set community for open-source workspace
    pub fn with_community(mut self, community: impl Into<String>) -> Self {
        self.community = Some(community.into());
        self
    }

    /// Validate the configuration
    pub fn validate(&self) -> CoreResult<()> {
        if self.workspace_name.is_empty() {
            return Err(CoreError::InvalidIdentity(
                "Workspace name cannot be empty".to_string(),
            ));
        }

        match self.workspace_type {
            WorkspaceType::Commercial => {
                if self.organization.is_none() {
                    return Err(CoreError::InvalidIdentity(
                        "Commercial workspace requires organization name".to_string(),
                    ));
                }
            }
            WorkspaceType::OpenSource => {
                if self.community.is_none() {
                    return Err(CoreError::InvalidIdentity(
                        "Open-source workspace requires community name".to_string(),
                    ));
                }
            }
            _ => {}
        }

        Ok(())
    }
}

/// Workspace initialization result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializationResult {
    /// Whether this is a new initialization
    pub is_new: bool,
    /// Workspace identity created/loaded
    pub identity: WorkspaceIdentity,
    /// Workspace version
    pub version: String,
    /// Directories created
    pub directories_created: Vec<PathBuf>,
    /// Files created
    pub files_created: Vec<PathBuf>,
    /// Initialization timestamp
    pub initialized_at: String,
}

/// Workspace initializer
pub struct WorkspaceInitializer {
    config: InitializationConfig,
}

impl WorkspaceInitializer {
    /// Create a new workspace initializer
    pub fn new(config: InitializationConfig) -> CoreResult<Self> {
        config.validate()?;
        Ok(WorkspaceInitializer { config })
    }

    /// Initialize the workspace
    pub async fn initialize<FS: FileSystem>(&self, fs: &FS) -> CoreResult<InitializationResult> {
        // Check if workspace already initialized
        let is_new = !self.is_initialized(fs).await?;

        // Create workspace identity
        let identity = self.create_identity();

        // Create directory structure
        let directories_created = self.create_directories(fs).await?;

        // Create metadata files
        let mut files_created = self.create_metadata_files(fs, &identity).await?;

        // Create governance documents
        let governance_files = self.create_governance_documents(fs, &identity).await?;
        files_created.extend(governance_files);

        // Create namespace registry
        self.create_namespace_registry(fs, &identity).await?;

        let result = InitializationResult {
            is_new,
            identity,
            version: "1.0.0".to_string(),
            directories_created,
            files_created,
            initialized_at: chrono::Utc::now().to_rfc3339(),
        };

        Ok(result)
    }

    /// Check if workspace is already initialized
    async fn is_initialized<FS: FileSystem>(&self, fs: &FS) -> CoreResult<bool> {
        let workspace_file = self.config.root_dir.join(".kiro/settings/workspace.yaml");
        Ok(fs.exists(&workspace_file).await?)
    }

    /// Create workspace identity
    pub fn create_identity(&self) -> WorkspaceIdentity {
        match self.config.workspace_type {
            WorkspaceType::Personal => {
                WorkspaceIdentity::personal(self.config.workspace_name.clone())
            }
            WorkspaceType::Commercial => WorkspaceIdentity::commercial(
                self.config.workspace_name.clone(),
                self.config.organization.clone().unwrap_or_default(),
            ),
            WorkspaceType::OpenSource => WorkspaceIdentity::open_source(
                self.config.workspace_name.clone(),
                self.config.community.clone().unwrap_or_default(),
            ),
        }
    }

    /// Create directory structure
    async fn create_directories<FS: FileSystem>(&self, fs: &FS) -> CoreResult<Vec<PathBuf>> {
        let mut created = Vec::new();

        let dirs = vec![
            "projects",
            "shared",
            "boilerplates",
            "templates",
            "knowledge-base",
            "best-practices",
            "operations",
            "checklists",
            "style-guides",
            ".kiro",
            ".kiro/specs",
            ".kiro/steering",
            ".kiro/settings",
        ];

        for dir in dirs {
            let path = self.config.root_dir.join(dir);
            if !fs.exists(&path).await? {
                fs.create_dir(&path).await?;
                created.push(path);
            }
        }

        Ok(created)
    }

    /// Create metadata files
    async fn create_metadata_files<FS: FileSystem>(
        &self,
        fs: &FS,
        identity: &WorkspaceIdentity,
    ) -> CoreResult<Vec<PathBuf>> {
        let mut created = Vec::new();

        // Create workspace.yaml
        let workspace_file = self.config.root_dir.join(".kiro/settings/workspace.yaml");
        if !fs.exists(&workspace_file).await? {
            let workspace_config = self.create_workspace_config(identity);
            let yaml = serde_yaml::to_string(&workspace_config)
                .map_err(|e| CoreError::Serialization(e.to_string()))?;
            fs.write(&workspace_file, yaml.as_bytes()).await?;
            created.push(workspace_file);
        }

        // Create compatibility-matrix.yaml
        let matrix_file = self
            .config
            .root_dir
            .join(".kiro/settings/compatibility-matrix.yaml");
        if !fs.exists(&matrix_file).await? {
            let matrix = self.create_compatibility_matrix();
            let yaml = serde_yaml::to_string(&matrix)
                .map_err(|e| CoreError::Serialization(e.to_string()))?;
            fs.write(&matrix_file, yaml.as_bytes()).await?;
            created.push(matrix_file);
        }

        // Create namespace-registry.yaml
        let registry_file = self
            .config
            .root_dir
            .join(".kiro/settings/namespace-registry.yaml");
        if !fs.exists(&registry_file).await? {
            let registry = self.create_namespace_registry_config();
            let yaml = serde_yaml::to_string(&registry)
                .map_err(|e| CoreError::Serialization(e.to_string()))?;
            fs.write(&registry_file, yaml.as_bytes()).await?;
            created.push(registry_file);
        }

        Ok(created)
    }

    /// Create governance documents
    async fn create_governance_documents<FS: FileSystem>(
        &self,
        fs: &FS,
        identity: &WorkspaceIdentity,
    ) -> CoreResult<Vec<PathBuf>> {
        let mut created = Vec::new();

        // Create GOVERNANCE.md
        let governance_file = self.config.root_dir.join("GOVERNANCE.md");
        if !fs.exists(&governance_file).await? {
            let content = self.create_governance_document(identity);
            fs.write(&governance_file, content.as_bytes()).await?;
            created.push(governance_file);
        }

        // Create CONTRIBUTING.md
        let contributing_file = self.config.root_dir.join("CONTRIBUTING.md");
        if !fs.exists(&contributing_file).await? {
            let content = self.create_contributing_document(identity);
            fs.write(&contributing_file, content.as_bytes()).await?;
            created.push(contributing_file);
        }

        // Create CONFLICT-RESOLUTION.md
        let conflict_file = self.config.root_dir.join("CONFLICT-RESOLUTION.md");
        if !fs.exists(&conflict_file).await? {
            let content = self.create_conflict_resolution_document();
            fs.write(&conflict_file, content.as_bytes()).await?;
            created.push(conflict_file);
        }

        Ok(created)
    }

    /// Create namespace registry
    async fn create_namespace_registry<FS: FileSystem>(
        &self,
        _fs: &FS,
        _identity: &WorkspaceIdentity,
    ) -> CoreResult<()> {
        // Namespace registry is created as part of metadata files
        Ok(())
    }

    /// Create workspace configuration
    fn create_workspace_config(&self, identity: &WorkspaceIdentity) -> serde_json::Value {
        serde_json::json!({
            "workspace": {
                "identity": {
                    "type": format!("{:?}", identity.workspace_type).to_lowercase(),
                    "name": identity.name,
                    "organization": identity.organization,
                    "community": identity.community,
                },
                "version": "1.0.0",
                "schema_version": "1.0",
                "created_at": chrono::Utc::now().to_rfc3339(),
                "namespace": {
                    "root": identity.namespace_root(),
                    "strategy": match identity.workspace_type {
                        WorkspaceType::Personal => "personal",
                        WorkspaceType::Commercial => "organizational",
                        WorkspaceType::OpenSource => "community",
                    }
                },
                "learning": {
                    "enabled": true,
                    "includes_proprietary": identity.workspace_type == WorkspaceType::Personal,
                    "includes_private": identity.workspace_type != WorkspaceType::OpenSource,
                },
                "licensing": {
                    "default_license": match identity.workspace_type {
                        WorkspaceType::Personal => "MIT",
                        WorkspaceType::Commercial => "Proprietary",
                        WorkspaceType::OpenSource => "Apache-2.0",
                    },
                    "enforce_compatibility": true,
                },
                "ip_boundaries": {
                    "enforce": identity.workspace_type != WorkspaceType::Personal,
                }
            }
        })
    }

    /// Create compatibility matrix
    fn create_compatibility_matrix(&self) -> serde_json::Value {
        serde_json::json!({
            "compatibility_matrix": {
                "workspace_version": "1.0.0",
                "schema_version": "1.0",
                "boilerplates": {},
                "templates": {},
                "created_at": chrono::Utc::now().to_rfc3339(),
            }
        })
    }

    /// Create namespace registry configuration
    fn create_namespace_registry_config(&self) -> serde_json::Value {
        serde_json::json!({
            "namespace_registry": {
                "namespaces": {},
                "reserved": [],
                "created_at": chrono::Utc::now().to_rfc3339(),
            }
        })
    }

    /// Create GOVERNANCE.md content
    fn create_governance_document(&self, identity: &WorkspaceIdentity) -> String {
        match identity.workspace_type {
            WorkspaceType::Personal => {
                format!(
                    r#"# Governance - {}

## Overview

This is a personal workspace for individual development and experimentation.

## Principles

- **Flexibility**: Minimal governance constraints
- **Learning**: All projects contribute to workspace learning
- **Privacy**: Optional privacy controls

## Roles

- **Owner**: Full control over workspace

## Decision Making

- Owner makes all decisions
- No approval required for changes

## Conflict Resolution

See CONFLICT-RESOLUTION.md for procedures.
"#,
                    identity.name
                )
            }
            WorkspaceType::Commercial => {
                format!(
                    r#"# Governance - {} ({})

## Overview

This is a commercial workspace for organizational development with strict governance.

## Principles

- **Compliance**: Strict compliance with organizational policies
- **IP Protection**: Intellectual property boundaries enforced
- **Accountability**: All changes audited and traceable
- **Quality**: High quality standards enforced

## Roles

- **Administrator**: Full workspace control
- **Architect**: System design and consistency
- **Developer**: Feature implementation
- **Reviewer**: Code review and approval

## Decision Making

- Architectural decisions: Architect + Developer approval
- Governance changes: Administrator approval
- Template updates: Architect approval
- Project creation: Developer request, Architect approval

## Compliance

- All projects must declare compliance requirements
- Security constraints enforced during generation
- Licensing validated for all dependencies

## Conflict Resolution

See CONFLICT-RESOLUTION.md for procedures.
"#,
                    identity.name,
                    identity
                        .organization
                        .as_ref()
                        .unwrap_or(&"Organization".to_string())
                )
            }
            WorkspaceType::OpenSource => {
                format!(
                    r#"# Governance - {} ({})

## Overview

This is an open-source workspace for community-driven development.

## Principles

- **Openness**: All projects are public by default
- **Community**: Community-driven decision making
- **Licensing**: OSS licenses only
- **Collaboration**: Collaborative development model

## Roles

- **Maintainer**: Project maintenance and releases
- **Contributor**: Feature implementation
- **Reviewer**: Code review and quality assurance
- **Community**: Feedback and suggestions

## Decision Making

- Feature decisions: Community discussion
- Release decisions: Maintainer approval
- Governance changes: Community consensus
- Template updates: Community review

## Licensing

- All projects must use OSS-compatible licenses
- License compatibility validated during generation
- Attribution required for all dependencies

## Conflict Resolution

See CONFLICT-RESOLUTION.md for procedures.
"#,
                    identity.name,
                    identity
                        .community
                        .as_ref()
                        .unwrap_or(&"Community".to_string())
                )
            }
        }
    }

    /// Create CONTRIBUTING.md content
    fn create_contributing_document(&self, identity: &WorkspaceIdentity) -> String {
        match identity.workspace_type {
            WorkspaceType::Personal => r#"# Contributing

This is a personal workspace. Contributions are welcome from the owner.

## Getting Started

1. Clone the workspace
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit for review

## Code Standards

- Follow the style guides in `/style-guides/`
- Use best practices from `/best-practices/`
- Reference templates in `/templates/`

## Workflow

1. Create a feature spec in `.kiro/specs/`
2. Implement the feature
3. Test the implementation
4. Update documentation
"#
            .to_string(),
            WorkspaceType::Commercial => r#"# Contributing

Thank you for contributing to our workspace. Please follow these guidelines.

## Getting Started

1. Fork the workspace
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## Code Standards

- Follow the style guides in `/style-guides/`
- Use best practices from `/best-practices/`
- Reference templates in `/templates/`
- Ensure compliance with governance rules

## Workflow

1. Create a feature spec in `.kiro/specs/`
2. Get architectural approval
3. Implement the feature
4. Pass code review
5. Get final approval
6. Merge to main

## Compliance

- All code must comply with workspace governance
- Security review required for sensitive changes
- Licensing validation required for dependencies

## Code of Conduct

- Be respectful and professional
- Provide constructive feedback
- Respect intellectual property boundaries
"#
            .to_string(),
            WorkspaceType::OpenSource => r#"# Contributing

We welcome contributions from the community! Please follow these guidelines.

## Getting Started

1. Fork the workspace
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## Code Standards

- Follow the style guides in `/style-guides/`
- Use best practices from `/best-practices/`
- Reference templates in `/templates/`
- Ensure OSS license compatibility

## Workflow

1. Create a feature spec in `.kiro/specs/`
2. Discuss with maintainers
3. Implement the feature
4. Pass code review
5. Get maintainer approval
6. Merge to main

## Licensing

- All contributions must be compatible with project licenses
- Include license headers in new files
- Respect existing license terms

## Code of Conduct

- Be respectful and inclusive
- Provide constructive feedback
- Respect community guidelines
- No harassment or discrimination
"#
            .to_string(),
        }
    }

    /// Create CONFLICT-RESOLUTION.md content
    fn create_conflict_resolution_document(&self) -> String {
        r#"# Conflict Resolution

This document describes procedures for resolving conflicts in the workspace.

## Types of Conflicts

### 1. Technical Conflicts

**Scenario**: Disagreement about technical approach or implementation

**Resolution Process**:
1. Document both perspectives
2. Research best practices
3. Evaluate trade-offs
4. Make decision based on workspace principles
5. Document rationale

### 2. Governance Conflicts

**Scenario**: Disagreement about workspace rules or policies

**Resolution Process**:
1. Review existing governance documents
2. Identify specific conflict
3. Propose resolution options
4. Get stakeholder input
5. Make decision with approval authority
6. Update governance documents

### 3. Metadata Conflicts

**Scenario**: Conflicting metadata or configuration

**Resolution Process**:
1. Identify conflict source
2. Check consistency rules
3. Apply precedence rules
4. Merge if compatible
5. Require manual resolution if incompatible
6. Document resolution

### 4. Approval Conflicts

**Scenario**: Disagreement about approval decision

**Resolution Process**:
1. Review approval criteria
2. Escalate to higher authority
3. Get additional review
4. Make final decision
5. Document rationale

## Escalation Path

1. **Level 1**: Direct discussion between parties
2. **Level 2**: Workspace administrator review
3. **Level 3**: Governance committee decision
4. **Level 4**: Executive decision

## Documentation

All conflicts and resolutions must be documented in the audit trail.

## Prevention

- Clear governance documents
- Well-defined decision criteria
- Regular communication
- Proactive conflict identification
"#
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialization_config_validation() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::Personal, "/tmp");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_commercial_workspace_requires_organization() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::Commercial, "/tmp");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_open_source_workspace_requires_community() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::OpenSource, "/tmp");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_workspace_identity_creation() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::Personal, "/tmp");
        let initializer = WorkspaceInitializer::new(config).unwrap();
        let identity = initializer.create_identity();
        assert_eq!(identity.workspace_type, WorkspaceType::Personal);
        assert_eq!(identity.name, "test-workspace");
    }
}
