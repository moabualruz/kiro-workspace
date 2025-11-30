//! Architecture metadata extraction
//!
//! Extracts system architecture information from source code structure.
//! Implements Requirements F27-3.1, F27-3.3, F27-3.4

use crate::documentation::{
    ArchitectureInfo, Component, DesignDecision, DocumentationError, Relationship, Result,
};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Extracts architecture metadata from source code
pub struct ArchitectureMetadataExtractor;

impl ArchitectureMetadataExtractor {
    /// Create a new architecture metadata extractor
    pub fn new() -> Self {
        Self
    }

    /// Extract module structure and component hierarchy
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Vector of components
    fn extract_module_structure(&self, source_dir: &Path) -> Result<Vec<Component>> {
        let mut components = Vec::new();

        // Define major components based on typical Rust project structure
        let major_dirs = vec![
            (
                "domain",
                "Domain layer containing business logic and entities",
            ),
            (
                "application",
                "Application layer containing services and handlers",
            ),
            (
                "infrastructure",
                "Infrastructure layer containing adapters and external integrations",
            ),
            (
                "interface",
                "Interface layer containing CLI and API endpoints",
            ),
            ("core", "Core utilities and abstractions"),
        ];

        for (dir_name, description) in major_dirs {
            let dir_path = source_dir.join(dir_name);
            if dir_path.exists() && dir_path.is_dir() {
                let mut component = Component::new(dir_name.to_string(), description.to_string());

                // Extract responsibility from module documentation
                component.responsibility = self.extract_module_responsibility(&dir_path)?;

                // Extract dependencies
                component.dependencies = self.extract_module_dependencies(&dir_path)?;

                // Extract public interfaces
                component.public_interfaces = self.extract_public_interfaces(&dir_path)?;

                components.push(component);
            }
        }

        Ok(components)
    }

    /// Extract module responsibility from documentation
    fn extract_module_responsibility(&self, module_path: &Path) -> Result<String> {
        let mod_file = module_path.join("mod.rs");

        if !mod_file.exists() {
            return Ok("Module".to_string());
        }

        let content = fs::read_to_string(&mod_file).map_err(DocumentationError::IoError)?;

        // Extract first doc comment
        for line in content.lines() {
            if line.trim().starts_with("//!") {
                return Ok(line.trim_start_matches("//!").trim().to_string());
            }
        }

        Ok("Module".to_string())
    }

    /// Extract module dependencies from imports
    fn extract_module_dependencies(&self, module_path: &Path) -> Result<Vec<String>> {
        let mod_file = module_path.join("mod.rs");

        if !mod_file.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&mod_file).map_err(DocumentationError::IoError)?;

        let mut dependencies = HashSet::new();

        for line in content.lines() {
            if line.trim().starts_with("use crate::") {
                if let Some(dep) = line.split("::").nth(1) {
                    dependencies.insert(
                        dep.split(|c: char| !c.is_alphanumeric() && c != '_')
                            .next()
                            .unwrap_or("")
                            .to_string(),
                    );
                }
            }
        }

        Ok(dependencies.into_iter().collect())
    }

    /// Extract public interfaces from module
    fn extract_public_interfaces(&self, module_path: &Path) -> Result<Vec<String>> {
        let mod_file = module_path.join("mod.rs");

        if !mod_file.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&mod_file).map_err(DocumentationError::IoError)?;

        let mut interfaces = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("pub trait ") {
                if let Some(name) = trimmed.split_whitespace().nth(2) {
                    interfaces.push(format!("trait {}", name));
                }
            } else if trimmed.starts_with("pub struct ") {
                if let Some(name) = trimmed.split_whitespace().nth(2) {
                    let name = name
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap_or("");
                    if !name.is_empty() {
                        interfaces.push(format!("struct {}", name));
                    }
                }
            }
        }

        Ok(interfaces)
    }

    /// Extract component dependencies (relationships between components)
    fn extract_component_relationships(&self, components: &[Component]) -> Vec<Relationship> {
        let mut relationships = Vec::new();

        for component in components {
            for dep in &component.dependencies {
                relationships.push(Relationship {
                    source: component.name.clone(),
                    target: dep.clone(),
                    relationship_type: "depends_on".to_string(),
                });
            }
        }

        relationships
    }

    /// Extract design decisions from architecture files
    fn extract_design_decisions(&self, source_dir: &Path) -> Result<Vec<DesignDecision>> {
        let mut decisions = Vec::new();

        // Look for ARCHITECTURE.md or similar files
        let arch_files = vec!["ARCHITECTURE.md", "DESIGN.md", "ARCHITECTURE_GUIDE.md"];

        for arch_file in arch_files {
            let path = source_dir.join(arch_file);
            if path.exists() {
                let content = fs::read_to_string(&path).map_err(DocumentationError::IoError)?;

                // Extract design decisions from markdown sections
                let lines: Vec<&str> = content.lines().collect();
                let mut i = 0;

                while i < lines.len() {
                    let line = lines[i];
                    if line.starts_with("## ") || line.starts_with("### ") {
                        let title = line.trim_start_matches('#').trim().to_string();
                        let mut rationale = String::new();

                        // Collect following lines as rationale
                        let mut j = i + 1;
                        while j < lines.len() && !lines[j].starts_with('#') && j < i + 5 {
                            if !lines[j].is_empty() {
                                rationale.push_str(lines[j]);
                                rationale.push(' ');
                            }
                            j += 1;
                        }

                        if !rationale.is_empty() {
                            decisions.push(DesignDecision {
                                title,
                                rationale: rationale.trim().to_string(),
                            });
                        }

                        i = j;
                    } else {
                        i += 1;
                    }
                }
            }
        }

        // If no design decisions found, provide defaults
        if decisions.is_empty() {
            decisions = vec![
                DesignDecision {
                    title: "Layered Architecture".to_string(),
                    rationale: "Separation of concerns with domain, application, infrastructure, and interface layers".to_string(),
                },
                DesignDecision {
                    title: "Trait-Based Design".to_string(),
                    rationale: "Use of Rust traits for abstraction and polymorphism".to_string(),
                },
                DesignDecision {
                    title: "Error Handling".to_string(),
                    rationale: "Explicit error handling using Result types".to_string(),
                },
            ];
        }

        Ok(decisions)
    }

    /// Extract architecture information from source code
    ///
    /// # Arguments
    ///
    /// * `source_dir` - Path to the source code directory
    ///
    /// # Returns
    ///
    /// Architecture information
    pub fn extract(&self, source_dir: &Path) -> Result<ArchitectureInfo> {
        let components = self.extract_module_structure(source_dir)?;
        let relationships = self.extract_component_relationships(&components);
        let design_decisions = self.extract_design_decisions(source_dir)?;

        let mut arch_info =
            ArchitectureInfo::new("System architecture with layered design pattern".to_string());
        arch_info.components = components;
        arch_info.relationships = relationships;
        arch_info.design_decisions = design_decisions;

        Ok(arch_info)
    }
}

impl Default for ArchitectureMetadataExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_architecture_extractor_creation() {
        let extractor = ArchitectureMetadataExtractor::new();
        assert_eq!(std::mem::size_of_val(&extractor), 0); // Zero-sized type
    }

    #[test]
    fn test_extract_component_relationships() {
        let extractor = ArchitectureMetadataExtractor::new();
        let mut component1 = Component::new("domain".to_string(), "Domain layer".to_string());
        component1.dependencies = vec!["core".to_string()];

        let components = vec![component1];
        let relationships = extractor.extract_component_relationships(&components);

        assert_eq!(relationships.len(), 1);
        assert_eq!(relationships[0].source, "domain");
        assert_eq!(relationships[0].target, "core");
        assert_eq!(relationships[0].relationship_type, "depends_on");
    }

    #[test]
    fn test_extract_design_decisions_defaults() {
        let extractor = ArchitectureMetadataExtractor::new();
        let decisions = extractor
            .extract_design_decisions(Path::new("./nonexistent"))
            .expect("Failed to extract decisions");

        assert_eq!(decisions.len(), 3);
        assert_eq!(decisions[0].title, "Layered Architecture");
        assert_eq!(decisions[1].title, "Trait-Based Design");
        assert_eq!(decisions[2].title, "Error Handling");
    }

    #[test]
    fn test_extract_module_responsibility_nonexistent() {
        let extractor = ArchitectureMetadataExtractor::new();
        let responsibility = extractor
            .extract_module_responsibility(Path::new("./nonexistent"))
            .expect("Failed to extract responsibility");

        assert_eq!(responsibility, "Module");
    }

    #[test]
    fn test_extract_module_dependencies_nonexistent() {
        let extractor = ArchitectureMetadataExtractor::new();
        let dependencies = extractor
            .extract_module_dependencies(Path::new("./nonexistent"))
            .expect("Failed to extract dependencies");

        assert!(dependencies.is_empty());
    }

    #[test]
    fn test_extract_public_interfaces_nonexistent() {
        let extractor = ArchitectureMetadataExtractor::new();
        let interfaces = extractor
            .extract_public_interfaces(Path::new("./nonexistent"))
            .expect("Failed to extract interfaces");

        assert!(interfaces.is_empty());
    }
}
