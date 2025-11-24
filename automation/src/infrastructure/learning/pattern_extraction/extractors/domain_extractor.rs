//! Domain pattern extractor implementation
//!
//! This module extracts domain patterns from entity definitions.
//! It detects patterns like Entity Relationships, Value Objects, Aggregate Roots, and Inheritance Hierarchies.

use crate::infrastructure::learning::pattern_extraction::models::{
    Cardinality, DomainPattern, DomainPatternType, EntityRelationship, RelationshipType,
};
use crate::infrastructure::learning::pattern_extraction::traits::DomainPatternExtractor;
use anyhow::Result;
use async_trait::async_trait;
use regex::Regex;

/// Concrete implementation of DomainPatternExtractor
pub struct DefaultDomainPatternExtractor;

impl DefaultDomainPatternExtractor {
    /// Create a new domain pattern extractor
    pub fn new() -> Self {
        DefaultDomainPatternExtractor
    }

    /// Identify entity definitions in code
    /// Looks for class/struct definitions that represent domain entities
    pub fn identify_entity_definitions(&self, code: &str) -> Vec<EntityDefinition> {
        let mut entities = Vec::new();

        // Pattern to match class/struct definitions
        let entity_pattern =
            Regex::new(r"(?:class|struct|interface)\s+([A-Z][a-zA-Z0-9]*)\s*(?:\{|:|\()")
                .unwrap_or_else(|_| Regex::new(r"(?:class|struct)\s+([A-Z][a-zA-Z0-9]*)").unwrap());

        for cap in entity_pattern.captures_iter(code) {
            if let Some(name) = cap.get(1) {
                let entity_name = name.as_str().to_string();

                // Extract the entity's properties/fields
                let properties = self.extract_entity_properties(code, &entity_name);

                // Determine if it's a value object, aggregate root, or regular entity
                let entity_type = self.classify_entity(&entity_name, &properties, code);

                entities.push(EntityDefinition {
                    name: entity_name,
                    properties,
                    entity_type,
                });
            }
        }

        entities
    }

    /// Extract properties/fields from an entity definition
    fn extract_entity_properties(&self, code: &str, entity_name: &str) -> Vec<String> {
        let mut properties = Vec::new();

        // Find the entity definition block
        let entity_start = match code
            .find(&format!("class {}", entity_name))
            .or_else(|| code.find(&format!("struct {}", entity_name)))
            .or_else(|| code.find(&format!("interface {}", entity_name)))
        {
            Some(pos) => pos,
            None => return properties,
        };

        // Find the opening brace
        let brace_start = match code[entity_start..].find('{') {
            Some(pos) => entity_start + pos,
            None => return properties,
        };

        // Find the closing brace
        let brace_end = match code[brace_start..].find('}') {
            Some(pos) => brace_start + pos,
            None => return properties,
        };

        let entity_block = &code[brace_start..=brace_end];

        // Extract property names (various language syntaxes)
        // Matches: name: Type, name: Type;, name = value, etc.
        let property_pattern = Regex::new(r"(?:private\s+|public\s+|protected\s+)?(?:var\s+|let\s+|const\s+)?([a-z_][a-zA-Z0-9_]*)\s*(?::|=|;)")
            .unwrap_or_else(|_| Regex::new(r"([a-z_][a-zA-Z0-9_]*)").unwrap());

        for cap in property_pattern.captures_iter(entity_block) {
            if let Some(prop) = cap.get(1) {
                let prop_name = prop.as_str().to_string();
                // Filter out common keywords
                if !self.is_keyword(&prop_name) {
                    properties.push(prop_name);
                }
            }
        }

        properties
    }

    /// Classify an entity as ValueObject, AggregateRoot, or regular Entity
    fn classify_entity(&self, _entity_name: &str, properties: &[String], code: &str) -> EntityType {
        // Value Objects are typically immutable and have no ID
        let has_id = properties
            .iter()
            .any(|p| p.contains("id") || p.contains("Id"));

        // Check if entity is marked as immutable or has value object indicators
        let is_immutable = code.contains("immutable")
            || code.contains("readonly")
            || code.contains("final class")
            || code.contains("data class");

        // Check for aggregate root indicators (has ID and manages other entities)
        let manages_entities = properties.iter().any(|p| {
            p.contains("items")
                || p.contains("children")
                || p.contains("members")
                || p.contains("entities")
                || p.contains("list")
                || p.contains("collection")
        });

        if !has_id && is_immutable {
            EntityType::ValueObject
        } else if has_id && manages_entities {
            EntityType::AggregateRoot
        } else {
            EntityType::Entity
        }
    }

    /// Detect relationships between entities
    pub fn detect_entity_relationships(
        &self,
        code: &str,
        entities: &[EntityDefinition],
    ) -> Vec<EntityRelationship> {
        let mut relationships = Vec::new();

        for entity in entities {
            // Look for property types that match other entities
            for property in &entity.properties {
                for other_entity in entities {
                    if entity.name != other_entity.name {
                        // Check if property type matches another entity
                        if self.is_property_of_type(code, property, &other_entity.name) {
                            let cardinality =
                                self.detect_cardinality(code, property, &other_entity.name);
                            let relationship_type = self.detect_relationship_type(&cardinality);

                            relationships.push(EntityRelationship {
                                from_entity: entity.name.clone(),
                                to_entity: other_entity.name.clone(),
                                relationship_type,
                                cardinality,
                            });
                        }
                    }
                }
            }
        }

        relationships
    }

    /// Check if a property is of a specific type
    fn is_property_of_type(&self, code: &str, property: &str, entity_type: &str) -> bool {
        // Look for property declarations with the entity type
        let patterns = vec![
            format!(r"{}\s*:\s*{}\s*[,;}}]", property, entity_type),
            format!(r"{}\s*:\s*Option<{}>\s*[,;}}]", property, entity_type),
            format!(r"{}\s*:\s*Vec<{}>\s*[,;}}]", property, entity_type),
            format!(r"{}\s*:\s*List<{}>\s*[,;}}]", property, entity_type),
            format!(r"{}\s*:\s*{}\\[\\]\s*[,;}}]", property, entity_type),
            format!(r"{}\s*:\s*{}\\?", property, entity_type),
        ];

        for pattern_str in patterns {
            if let Ok(re) = Regex::new(&pattern_str) {
                if re.is_match(code) {
                    return true;
                }
            }
        }

        false
    }

    /// Detect cardinality of a relationship
    fn detect_cardinality(&self, code: &str, property: &str, entity_type: &str) -> Cardinality {
        // Check for collection types (Vec, List, Array, Set)
        let is_collection = code.contains(&format!("{}: Vec<{}>", property, entity_type))
            || code.contains(&format!("{}: List<{}>", property, entity_type))
            || code.contains(&format!("{}: {}[]", property, entity_type))
            || code.contains(&format!("{}: Set<{}>", property, entity_type))
            || code.contains(&format!("{}: Collection<{}>", property, entity_type));

        // Check for optional types (Option, ?, nullable)
        let is_optional = code.contains(&format!("{}: Option<{}>", property, entity_type))
            || code.contains(&format!("{}: {}?", property, entity_type))
            || code.contains(&format!("{}: Optional<{}>", property, entity_type))
            || code.contains(&format!("{}: Nullable<{}>", property, entity_type));

        match (is_collection, is_optional) {
            (true, true) => Cardinality::ZeroOrMany,
            (true, false) => Cardinality::OneOrMany,
            (false, true) => Cardinality::ZeroOrOne,
            (false, false) => Cardinality::One,
        }
    }

    /// Detect relationship type based on cardinality
    fn detect_relationship_type(&self, cardinality: &Cardinality) -> RelationshipType {
        match cardinality {
            Cardinality::One | Cardinality::ZeroOrOne => RelationshipType::OneToOne,
            Cardinality::OneOrMany | Cardinality::ZeroOrMany => RelationshipType::OneToMany,
        }
    }

    /// Detect Entity Relationship pattern
    pub fn detect_entity_relationship_pattern(&self, code: &str) -> Option<DomainPattern> {
        let entities = self.identify_entity_definitions(code);

        if entities.is_empty() {
            return None;
        }

        let relationships = self.detect_entity_relationships(code, &entities);

        if relationships.is_empty() {
            return None;
        }

        let entity_refs: Vec<String> = entities.iter().map(|e| &e.name).cloned().collect();

        Some(DomainPattern {
            pattern_name: "Entity Relationship".to_string(),
            pattern_type: DomainPatternType::EntityRelationship,
            entity_references: entity_refs,
            relationships,
            description: "Entity Relationship pattern detected. Entities have defined relationships with cardinality.".to_string(),
        })
    }

    /// Detect Value Object pattern
    pub fn detect_value_object_pattern(&self, code: &str) -> Option<DomainPattern> {
        let entities = self.identify_entity_definitions(code);

        let value_objects: Vec<String> = entities
            .iter()
            .filter(|e| e.entity_type == EntityType::ValueObject)
            .map(|e| &e.name)
            .cloned()
            .collect();

        if value_objects.is_empty() {
            return None;
        }

        Some(DomainPattern {
            pattern_name: "Value Object".to_string(),
            pattern_type: DomainPatternType::ValueObject,
            entity_references: value_objects,
            relationships: Vec::new(),
            description: "Value Object pattern detected. Immutable objects with no identity."
                .to_string(),
        })
    }

    /// Detect Aggregate Root pattern
    pub fn detect_aggregate_root_pattern(&self, code: &str) -> Option<DomainPattern> {
        let entities = self.identify_entity_definitions(code);

        let aggregate_roots: Vec<String> = entities
            .iter()
            .filter(|e| e.entity_type == EntityType::AggregateRoot)
            .map(|e| &e.name)
            .cloned()
            .collect();

        if aggregate_roots.is_empty() {
            return None;
        }

        Some(DomainPattern {
            pattern_name: "Aggregate Root".to_string(),
            pattern_type: DomainPatternType::AggregateRoot,
            entity_references: aggregate_roots,
            relationships: Vec::new(),
            description: "Aggregate Root pattern detected. Entities that manage other entities."
                .to_string(),
        })
    }

    /// Detect Inheritance Hierarchy pattern
    pub fn detect_inheritance_hierarchy_pattern(&self, code: &str) -> Option<DomainPattern> {
        // Look for inheritance patterns (extends, implements, :)
        let inheritance_pattern = Regex::new(r"(?:class|struct)\s+([A-Z][a-zA-Z0-9]*)\s+(?:extends|implements|:)\s+([A-Z][a-zA-Z0-9]*)")
            .ok()?;

        let mut hierarchies = Vec::new();
        for cap in inheritance_pattern.captures_iter(code) {
            if let (Some(child), Some(parent)) = (cap.get(1), cap.get(2)) {
                hierarchies.push(format!("{} -> {}", child.as_str(), parent.as_str()));
            }
        }

        if hierarchies.is_empty() {
            return None;
        }

        let entity_refs: Vec<String> = hierarchies
            .iter()
            .flat_map(|h| h.split(" -> ").map(|s| s.to_string()).collect::<Vec<_>>())
            .collect();

        Some(DomainPattern {
            pattern_name: "Inheritance Hierarchy".to_string(),
            pattern_type: DomainPatternType::InheritanceHierarchy,
            entity_references: entity_refs,
            relationships: Vec::new(),
            description: format!(
                "Inheritance Hierarchy pattern detected. {} inheritance relationships found.",
                hierarchies.len()
            ),
        })
    }

    /// Check if a string is a keyword
    fn is_keyword(&self, word: &str) -> bool {
        matches!(
            word,
            "fn" | "function"
                | "def"
                | "class"
                | "struct"
                | "interface"
                | "public"
                | "private"
                | "protected"
                | "static"
                | "const"
                | "let"
                | "var"
                | "return"
                | "if"
                | "else"
                | "for"
                | "while"
                | "match"
                | "case"
                | "new"
                | "this"
                | "super"
                | "self"
                | "impl"
                | "trait"
                | "type"
                | "async"
                | "await"
                | "try"
                | "catch"
                | "throw"
                | "finally"
        )
    }
}

impl Default for DefaultDomainPatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

/// Represents an entity definition
#[derive(Debug, Clone)]
pub struct EntityDefinition {
    pub name: String,
    pub properties: Vec<String>,
    pub entity_type: EntityType,
}

/// Type of entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityType {
    Entity,
    ValueObject,
    AggregateRoot,
}

#[async_trait]
impl DomainPatternExtractor for DefaultDomainPatternExtractor {
    async fn extract(&self, code: &str, _language: &str) -> Result<Vec<DomainPattern>> {
        let mut patterns = Vec::new();

        // Try to detect each domain pattern
        if let Some(pattern) = self.detect_entity_relationship_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_value_object_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_aggregate_root_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_inheritance_hierarchy_pattern(code) {
            patterns.push(pattern);
        }

        Ok(patterns)
    }

    fn identify_entities(&self, code: &str) -> Result<Vec<String>> {
        let entities = self.identify_entity_definitions(code);
        Ok(entities.iter().map(|e| &e.name).cloned().collect())
    }

    fn detect_relationships(&self, _entities: &[String]) -> Vec<EntityRelationship> {
        // This is a simplified version that would need the full code context
        // For now, return empty as the main detection happens in extract()
        Vec::new()
    }
}
