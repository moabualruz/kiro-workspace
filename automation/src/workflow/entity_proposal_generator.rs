//! Entity Proposal Generator
//!
//! Generates entity proposals from domain analysis and glossary.
//! Implements interactive entity discovery with relationship management.

use super::domain_discovery::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Entity proposal generator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityProposalGenerator {
    /// Proposed entities
    pub entities: HashMap<String, ProposedEntity>,
    /// Entity relationships
    pub relationships: Vec<EntityRelationshipProposal>,
    /// Generation statistics
    pub statistics: GenerationStatistics,
}

/// Entity relationship proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRelationshipProposal {
    /// Source entity
    pub source_entity: String,
    /// Target entity
    pub target_entity: String,
    /// Relationship type
    pub relationship_type: RelationshipType,
    /// Confidence score
    pub confidence: f64,
}

/// Generation statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationStatistics {
    /// Number of entities proposed
    pub entities_proposed: usize,
    /// Number of relationships identified
    pub relationships_identified: usize,
    /// Average confidence
    pub average_confidence: f64,
}

impl EntityProposalGenerator {
    /// Create a new entity proposal generator
    pub fn new() -> Self {
        EntityProposalGenerator {
            entities: HashMap::new(),
            relationships: Vec::new(),
            statistics: GenerationStatistics {
                entities_proposed: 0,
                relationships_identified: 0,
                average_confidence: 0.0,
            },
        }
    }

    /// Propose an entity
    pub fn propose_entity(&mut self, entity: ProposedEntity) -> DomainDiscoveryResult<()> {
        if entity.name.is_empty() {
            return Err(DomainDiscoveryError::InvalidTerm(
                "Entity name cannot be empty".to_string(),
            ));
        }

        self.entities.insert(entity.name.clone(), entity);
        self.statistics.entities_proposed += 1;
        self.update_average_confidence();
        Ok(())
    }

    /// Get a proposed entity
    pub fn get_entity(&self, name: &str) -> Option<&ProposedEntity> {
        self.entities.get(name)
    }

    /// Update a proposed entity
    pub fn update_entity(&mut self, entity: ProposedEntity) -> DomainDiscoveryResult<()> {
        if !self.entities.contains_key(&entity.name) {
            return Err(DomainDiscoveryError::EntityNotFound(entity.name.clone()));
        }

        self.entities.insert(entity.name.clone(), entity);
        self.update_average_confidence();
        Ok(())
    }

    /// Add attribute to entity
    pub fn add_attribute(
        &mut self,
        entity_name: &str,
        attribute: EntityAttribute,
    ) -> DomainDiscoveryResult<()> {
        if let Some(entity) = self.entities.get_mut(entity_name) {
            entity.add_attribute(attribute);
            Ok(())
        } else {
            Err(DomainDiscoveryError::EntityNotFound(
                entity_name.to_string(),
            ))
        }
    }

    /// Add relationship to entity
    pub fn add_relationship(
        &mut self,
        source_entity: &str,
        relationship: EntityRelationship,
    ) -> DomainDiscoveryResult<()> {
        if !self.entities.contains_key(source_entity) {
            return Err(DomainDiscoveryError::EntityNotFound(
                source_entity.to_string(),
            ));
        }

        if let Some(entity) = self.entities.get_mut(source_entity) {
            entity.add_relationship(relationship.clone());
        }

        let proposal = EntityRelationshipProposal {
            source_entity: source_entity.to_string(),
            target_entity: relationship.target_entity.clone(),
            relationship_type: relationship.relationship_type.clone(),
            confidence: 0.8,
        };

        self.relationships.push(proposal);
        self.statistics.relationships_identified += 1;
        Ok(())
    }

    /// Validate entity relationships
    pub fn validate_relationships(&self) -> Vec<RelationshipValidationIssue> {
        let mut issues = Vec::new();

        for rel in &self.relationships {
            // Check if target entity exists
            if !self.entities.contains_key(&rel.target_entity) {
                issues.push(RelationshipValidationIssue {
                    source: rel.source_entity.clone(),
                    target: rel.target_entity.clone(),
                    issue_type: RelationshipIssueType::TargetEntityNotFound,
                    message: format!("Target entity '{}' not found", rel.target_entity),
                });
            }

            // Check for circular relationships
            if rel.source_entity == rel.target_entity {
                issues.push(RelationshipValidationIssue {
                    source: rel.source_entity.clone(),
                    target: rel.target_entity.clone(),
                    issue_type: RelationshipIssueType::CircularRelationship,
                    message: "Entity cannot have relationship with itself".to_string(),
                });
            }
        }

        issues
    }

    /// Get all proposed entities
    pub fn get_all_entities(&self) -> Vec<&ProposedEntity> {
        self.entities.values().collect()
    }

    /// Get all relationships
    pub fn get_all_relationships(&self) -> &[EntityRelationshipProposal] {
        &self.relationships
    }

    /// Generate entity summary
    pub fn generate_summary(&self) -> EntityGenerationSummary {
        EntityGenerationSummary {
            total_entities: self.entities.len(),
            total_attributes: self.entities.values().map(|e| e.attributes.len()).sum(),
            total_relationships: self.relationships.len(),
            average_confidence: self.statistics.average_confidence,
            validation_issues: self.validate_relationships().len(),
        }
    }

    /// Export entities as YAML
    pub fn to_yaml(&self) -> DomainDiscoveryResult<String> {
        let entities_data = serde_yaml::to_string(&self.entities)
            .map_err(|e| DomainDiscoveryError::ParseError(e.to_string()))?;
        Ok(entities_data)
    }

    /// Export entities as Markdown
    pub fn to_markdown(&self) -> String {
        let mut markdown = String::from("# Proposed Entities\n\n");

        for entity in self.get_all_entities() {
            markdown.push_str(&format!("## {}\n\n", entity.name));
            markdown.push_str(&format!("**Description**: {}\n\n", entity.description));
            markdown.push_str(&format!(
                "**Confidence**: {:.0}%\n\n",
                entity.confidence * 100.0
            ));

            if !entity.attributes.is_empty() {
                markdown.push_str("### Attributes\n\n");
                for attr in &entity.attributes {
                    let required = if attr.required {
                        "required"
                    } else {
                        "optional"
                    };
                    markdown.push_str(&format!(
                        "- **{}** ({}): {}\n",
                        attr.name, attr.attribute_type, required
                    ));
                    if let Some(desc) = &attr.description {
                        markdown.push_str(&format!("  - {}\n", desc));
                    }
                }
                markdown.push_str("\n");
            }

            if !entity.relationships.is_empty() {
                markdown.push_str("### Relationships\n\n");
                for rel in &entity.relationships {
                    markdown.push_str(&format!(
                        "- {} {} {}\n",
                        entity.name, rel.relationship_type, rel.target_entity
                    ));
                    if let Some(desc) = &rel.description {
                        markdown.push_str(&format!("  - {}\n", desc));
                    }
                }
                markdown.push_str("\n");
            }
        }

        markdown
    }

    /// Update average confidence
    fn update_average_confidence(&mut self) {
        if self.entities.is_empty() {
            self.statistics.average_confidence = 0.0;
        } else {
            let total: f64 = self.entities.values().map(|e| e.confidence).sum();
            self.statistics.average_confidence = total / self.entities.len() as f64;
        }
    }

    /// Get statistics
    pub fn get_statistics(&self) -> &GenerationStatistics {
        &self.statistics
    }
}

/// Relationship validation issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipValidationIssue {
    /// Source entity
    pub source: String,
    /// Target entity
    pub target: String,
    /// Issue type
    pub issue_type: RelationshipIssueType,
    /// Issue message
    pub message: String,
}

/// Relationship issue type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RelationshipIssueType {
    /// Target entity not found
    TargetEntityNotFound,
    /// Circular relationship
    CircularRelationship,
    /// Invalid cardinality
    InvalidCardinality,
}

/// Entity generation summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityGenerationSummary {
    /// Total entities proposed
    pub total_entities: usize,
    /// Total attributes
    pub total_attributes: usize,
    /// Total relationships
    pub total_relationships: usize,
    /// Average confidence
    pub average_confidence: f64,
    /// Number of validation issues
    pub validation_issues: usize,
}

impl Default for EntityProposalGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator_creation() {
        let generator = EntityProposalGenerator::new();
        assert_eq!(generator.entities.len(), 0);
        assert_eq!(generator.relationships.len(), 0);
    }

    #[test]
    fn test_propose_entity() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());

        generator.propose_entity(entity).unwrap();
        assert_eq!(generator.entities.len(), 1);
        assert_eq!(generator.statistics.entities_proposed, 1);
    }

    #[test]
    fn test_add_attribute() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        generator.propose_entity(entity).unwrap();

        let attr = EntityAttribute::new("id".to_string(), "UUID".to_string(), true);
        generator.add_attribute("Order", attr).unwrap();

        let updated = generator.get_entity("Order").unwrap();
        assert_eq!(updated.attributes.len(), 1);
    }

    #[test]
    fn test_add_relationship() {
        let mut generator = EntityProposalGenerator::new();
        let order = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        let customer = ProposedEntity::new("Customer".to_string(), "Customer entity".to_string());

        generator.propose_entity(order).unwrap();
        generator.propose_entity(customer).unwrap();

        let rel = EntityRelationship::new("Customer".to_string(), RelationshipType::ManyToOne);
        generator.add_relationship("Order", rel).unwrap();

        assert_eq!(generator.relationships.len(), 1);
        assert_eq!(generator.statistics.relationships_identified, 1);
    }

    #[test]
    fn test_validate_relationships() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        generator.propose_entity(entity).unwrap();

        let rel =
            EntityRelationship::new("UndefinedEntity".to_string(), RelationshipType::ManyToOne);
        generator.add_relationship("Order", rel).unwrap();

        let issues = generator.validate_relationships();
        assert_eq!(issues.len(), 1);
        assert_eq!(
            issues[0].issue_type,
            RelationshipIssueType::TargetEntityNotFound
        );
    }

    #[test]
    fn test_to_markdown() {
        let mut generator = EntityProposalGenerator::new();
        let mut entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        entity.add_attribute(EntityAttribute::new(
            "id".to_string(),
            "UUID".to_string(),
            true,
        ));

        generator.propose_entity(entity).unwrap();

        let markdown = generator.to_markdown();
        assert!(markdown.contains("# Proposed Entities"));
        assert!(markdown.contains("## Order"));
        assert!(markdown.contains("### Attributes"));
    }

    #[test]
    fn test_generate_summary() {
        let mut generator = EntityProposalGenerator::new();
        let entity = ProposedEntity::new("Order".to_string(), "Order entity".to_string());
        generator.propose_entity(entity).unwrap();

        let summary = generator.generate_summary();
        assert_eq!(summary.total_entities, 1);
    }
}
