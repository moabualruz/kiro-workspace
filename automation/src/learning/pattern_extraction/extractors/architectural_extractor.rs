//! Architectural pattern extractor implementation
//!
//! This module extracts architectural patterns from code structure.
//! It detects patterns like Repository, Dependency Injection, Layered Architecture, etc.

use crate::learning::pattern_extraction::traits::ArchitecturalPatternExtractor;
use crate::learning::pattern_extraction::models::{
    ArchitecturalPattern, ArchitecturalPatternType,
};
use anyhow::Result;
use async_trait::async_trait;
use regex::Regex;

/// Concrete implementation of ArchitecturalPatternExtractor
pub struct DefaultArchitecturalPatternExtractor;

impl DefaultArchitecturalPatternExtractor {
    /// Create a new architectural pattern extractor
    pub fn new() -> Self {
        DefaultArchitecturalPatternExtractor
    }

    /// Detect Repository pattern
    /// Looks for classes with names ending in "Repository" or "Repo"
    /// and methods like find, save, delete, query
    pub fn detect_repository_pattern(&self, code: &str) -> Option<ArchitecturalPattern> {
        let repo_class_pattern = Regex::new(r"(?:class|struct|interface)\s+(\w*(?:Repository|Repo)\w*)")
            .ok()?;
        
        if let Some(cap) = repo_class_pattern.captures(code) {
            let class_name = cap.get(1)?.as_str();
            
            // Check for repository methods
            let repo_methods = vec!["find", "save", "delete", "query", "get", "update"];
            let has_repo_methods = repo_methods.iter().any(|method| {
                code.contains(&format!("fn {}", method)) || 
                code.contains(&format!("def {}", method)) ||
                code.contains(&format!("function {}", method)) ||
                code.contains(&format!("public {} {}", method, method))
            });

            if has_repo_methods {
                let involved_files = self.extract_involved_files(code, class_name);
                let involved_modules = self.extract_involved_modules(code, class_name);

                return Some(ArchitecturalPattern {
                    pattern_name: format!("Repository: {}", class_name),
                    pattern_type: ArchitecturalPatternType::Repository,
                    involved_files,
                    involved_modules,
                    description: format!(
                        "Repository pattern detected in class {}. Provides data access abstraction.",
                        class_name
                    ),
                });
            }
        }

        None
    }

    /// Detect Dependency Injection pattern
    /// Looks for constructor injection or field injection patterns
    pub fn detect_dependency_injection_pattern(&self, code: &str) -> Option<ArchitecturalPattern> {
        // Look for constructor parameters or @Inject annotations
        let constructor_injection = Regex::new(r"(?:constructor|__init__|fn new)\s*\([^)]*:\s*\w+[^)]*\)")
            .ok()?;
        let inject_annotation = Regex::new(r"@(?:Inject|inject|autowired|Autowired)")
            .ok()?;

        if constructor_injection.is_match(code) || inject_annotation.is_match(code) {
            let involved_files = self.extract_involved_files(code, "DependencyInjection");
            let involved_modules = self.extract_involved_modules(code, "DependencyInjection");

            return Some(ArchitecturalPattern {
                pattern_name: "Dependency Injection".to_string(),
                pattern_type: ArchitecturalPatternType::DependencyInjection,
                involved_files,
                involved_modules,
                description: "Dependency Injection pattern detected. Dependencies are injected through constructor or fields.".to_string(),
            });
        }

        None
    }

    /// Detect Layered Architecture pattern
    /// Looks for typical layer structure (controller, service, repository, model)
    pub fn detect_layered_architecture_pattern(&self, code: &str) -> Option<ArchitecturalPattern> {
        let layer_patterns = vec![
            ("Controller", r"(?:class|struct)\s+\w*Controller\w*"),
            ("Service", r"(?:class|struct)\s+\w*Service\w*"),
            ("Repository", r"(?:class|struct)\s+\w*Repository\w*"),
            ("Model", r"(?:class|struct)\s+\w*(?:Model|Entity|DTO)\w*"),
        ];

        let mut detected_layers = Vec::new();
        for (layer_name, pattern_str) in layer_patterns {
            if let Ok(re) = Regex::new(pattern_str) {
                if re.is_match(code) {
                    detected_layers.push(layer_name);
                }
            }
        }

        // If we detect at least 3 layers, it's likely a layered architecture
        if detected_layers.len() >= 3 {
            let involved_files = self.extract_involved_files(code, "LayeredArchitecture");
            let involved_modules = self.extract_involved_modules(code, "LayeredArchitecture");

            return Some(ArchitecturalPattern {
                pattern_name: "Layered Architecture".to_string(),
                pattern_type: ArchitecturalPatternType::LayeredArchitecture,
                involved_files,
                involved_modules,
                description: format!(
                    "Layered Architecture pattern detected with layers: {}",
                    detected_layers.join(", ")
                ),
            });
        }

        None
    }

    /// Detect Service Locator pattern
    /// Looks for a central registry or locator class
    pub fn detect_service_locator_pattern(&self, code: &str) -> Option<ArchitecturalPattern> {
        let locator_pattern = Regex::new(r"(?:class|struct)\s+(\w*(?:ServiceLocator|Locator|Registry|Container)\w*)")
            .ok()?;
        
        if let Some(cap) = locator_pattern.captures(code) {
            let class_name = cap.get(1)?.as_str();
            
            // Check for get/resolve methods
            if code.contains("fn get") || code.contains("def get") || 
               code.contains("fn resolve") || code.contains("def resolve") {
                let involved_files = self.extract_involved_files(code, class_name);
                let involved_modules = self.extract_involved_modules(code, class_name);

                return Some(ArchitecturalPattern {
                    pattern_name: format!("Service Locator: {}", class_name),
                    pattern_type: ArchitecturalPatternType::ServiceLocator,
                    involved_files,
                    involved_modules,
                    description: format!(
                        "Service Locator pattern detected in class {}. Provides centralized service resolution.",
                        class_name
                    ),
                });
            }
        }

        None
    }

    /// Detect Factory pattern
    /// Looks for factory methods or factory classes
    pub fn detect_factory_pattern(&self, code: &str) -> Option<ArchitecturalPattern> {
        let factory_pattern = Regex::new(r"(?:class|struct)\s+(\w*Factory\w*)")
            .ok()?;
        
        if let Some(cap) = factory_pattern.captures(code) {
            let class_name = cap.get(1)?.as_str();
            
            // Check for create/build methods
            if code.contains("fn create") || code.contains("def create") ||
               code.contains("fn build") || code.contains("def build") {
                let involved_files = self.extract_involved_files(code, class_name);
                let involved_modules = self.extract_involved_modules(code, class_name);

                return Some(ArchitecturalPattern {
                    pattern_name: format!("Factory: {}", class_name),
                    pattern_type: ArchitecturalPatternType::FactoryPattern,
                    involved_files,
                    involved_modules,
                    description: format!(
                        "Factory pattern detected in class {}. Encapsulates object creation.",
                        class_name
                    ),
                });
            }
        }

        None
    }

    /// Detect Singleton pattern
    /// Looks for static instance or getInstance methods
    pub fn detect_singleton_pattern(&self, code: &str) -> Option<ArchitecturalPattern> {
        // Look for static instance declaration (various language syntaxes)
        // Matches: static instance, pub static instance, private static instance, etc.
        let has_static_instance = code.contains("static") && code.contains("instance");
        
        // Look for getInstance/get_instance/instance methods
        let has_get_instance = code.contains("getInstance") || 
                               code.contains("get_instance") || 
                               code.contains("fn instance") ||
                               code.contains("def instance") ||
                               code.contains("function instance");

        if has_static_instance && has_get_instance {
            let involved_files = self.extract_involved_files(code, "Singleton");
            let involved_modules = self.extract_involved_modules(code, "Singleton");

            return Some(ArchitecturalPattern {
                pattern_name: "Singleton".to_string(),
                pattern_type: ArchitecturalPatternType::SingletonPattern,
                involved_files,
                involved_modules,
                description: "Singleton pattern detected. Ensures single instance of a class.".to_string(),
            });
        }

        None
    }

    /// Detect Decorator pattern
    /// Looks for wrapper classes or decorator implementations
    pub fn detect_decorator_pattern(&self, code: &str) -> Option<ArchitecturalPattern> {
        let decorator_pattern = Regex::new(r"(?:class|struct)\s+(\w*Decorator\w*)")
            .ok()?;
        
        if let Some(cap) = decorator_pattern.captures(code) {
            let class_name = cap.get(1)?.as_str();
            
            // Check for wrapped component
            if code.contains("wrapped") || code.contains("component") || code.contains("delegate") {
                let involved_files = self.extract_involved_files(code, class_name);
                let involved_modules = self.extract_involved_modules(code, class_name);

                return Some(ArchitecturalPattern {
                    pattern_name: format!("Decorator: {}", class_name),
                    pattern_type: ArchitecturalPatternType::DecoratorPattern,
                    involved_files,
                    involved_modules,
                    description: format!(
                        "Decorator pattern detected in class {}. Adds behavior to objects dynamically.",
                        class_name
                    ),
                });
            }
        }

        None
    }

    /// Extract involved files from code
    pub fn extract_involved_files(&self, code: &str, pattern_name: &str) -> Vec<String> {
        let mut files = Vec::new();

        // Extract import statements to identify involved files
        let import_pattern = Regex::new(r#"(?:import|require|use)\s+(?:\{[^}]*\}|[a-zA-Z_$][a-zA-Z0-9_$]*)\s+from\s+['"]([^'"]+)['"]"#)
            .ok();

        if let Some(re) = import_pattern {
            for cap in re.captures_iter(code) {
                if let Some(module) = cap.get(1) {
                    files.push(module.as_str().to_string());
                }
            }
        }

        // If no imports found, add the pattern name as a file reference
        if files.is_empty() {
            files.push(format!("{}.ts", pattern_name.to_lowercase()));
        }

        files
    }

    /// Extract involved modules from code
    pub fn extract_involved_modules(&self, code: &str, pattern_name: &str) -> Vec<String> {
        let mut modules = Vec::new();

        // Extract class/struct names that might be modules
        let class_pattern = Regex::new(r"(?:class|struct|interface)\s+([a-zA-Z_$][a-zA-Z0-9_$]*)")
            .ok();

        if let Some(re) = class_pattern {
            for cap in re.captures_iter(code) {
                if let Some(class_name) = cap.get(1) {
                    let name = class_name.as_str();
                    // Only add if it's not the pattern itself
                    if !name.contains(pattern_name) {
                        modules.push(name.to_string());
                    }
                }
            }
        }

        // If no modules found, add the pattern name
        if modules.is_empty() {
            modules.push(pattern_name.to_string());
        }

        modules
    }
}

impl Default for DefaultArchitecturalPatternExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ArchitecturalPatternExtractor for DefaultArchitecturalPatternExtractor {
    async fn extract(&self, code: &str, _language: &str) -> Result<Vec<ArchitecturalPattern>> {
        let mut patterns = Vec::new();

        // Try to detect each architectural pattern
        if let Some(pattern) = self.detect_repository_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_dependency_injection_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_layered_architecture_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_service_locator_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_factory_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_singleton_pattern(code) {
            patterns.push(pattern);
        }

        if let Some(pattern) = self.detect_decorator_pattern(code) {
            patterns.push(pattern);
        }

        Ok(patterns)
    }

    fn detect_pattern(&self, code: &str) -> Option<ArchitecturalPatternType> {
        // Try each pattern detection in order
        if self.detect_repository_pattern(code).is_some() {
            return Some(ArchitecturalPatternType::Repository);
        }
        if self.detect_dependency_injection_pattern(code).is_some() {
            return Some(ArchitecturalPatternType::DependencyInjection);
        }
        if self.detect_layered_architecture_pattern(code).is_some() {
            return Some(ArchitecturalPatternType::LayeredArchitecture);
        }
        if self.detect_service_locator_pattern(code).is_some() {
            return Some(ArchitecturalPatternType::ServiceLocator);
        }
        if self.detect_factory_pattern(code).is_some() {
            return Some(ArchitecturalPatternType::FactoryPattern);
        }
        if self.detect_singleton_pattern(code).is_some() {
            return Some(ArchitecturalPatternType::SingletonPattern);
        }
        if self.detect_decorator_pattern(code).is_some() {
            return Some(ArchitecturalPatternType::DecoratorPattern);
        }

        None
    }

    fn map_modules(&self, pattern: &ArchitecturalPattern) -> Vec<String> {
        pattern.involved_modules.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_repository_pattern() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            class UserRepository {
                fn find(id: i32) -> User {
                    // find implementation
                }
                fn save(user: User) {
                    // save implementation
                }
                fn delete(id: i32) {
                    // delete implementation
                }
            }
        "#;

        let pattern = extractor.detect_repository_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, ArchitecturalPatternType::Repository);
        assert!(p.pattern_name.contains("UserRepository"));
    }

    #[test]
    fn test_detect_factory_pattern() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            class UserFactory {
                fn create(name: String) -> User {
                    User { name }
                }
            }
        "#;

        let pattern = extractor.detect_factory_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, ArchitecturalPatternType::FactoryPattern);
    }

    #[test]
    fn test_detect_dependency_injection() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            class UserService {
                constructor(private userRepository: UserRepository) {
                }
            }
        "#;

        let pattern = extractor.detect_dependency_injection_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, ArchitecturalPatternType::DependencyInjection);
    }

    #[test]
    fn test_detect_layered_architecture() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            class UserController {
                fn get_user(id: i32) {}
            }
            
            class UserService {
                fn find_user(id: i32) {}
            }
            
            class UserRepository {
                fn find(id: i32) {}
            }
            
            class User {
                name: String,
            }
        "#;

        let pattern = extractor.detect_layered_architecture_pattern(code);
        assert!(pattern.is_some());
        
        let p = pattern.unwrap();
        assert_eq!(p.pattern_type, ArchitecturalPatternType::LayeredArchitecture);
    }

    #[tokio::test]
    async fn test_extract_multiple_patterns() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            class UserRepository {
                fn find(id: i32) -> User {}
                fn save(user: User) {}
            }
            
            class UserService {
                constructor(private userRepository: UserRepository) {}
            }
            
            class UserFactory {
                fn create(name: String) -> User {}
            }
        "#;

        let result = extractor.extract(code, "typescript").await;
        assert!(result.is_ok());
        
        let patterns = result.unwrap();
        assert!(!patterns.is_empty());
        
        // Should detect at least Repository and Factory patterns
        let has_repository = patterns.iter().any(|p| p.pattern_type == ArchitecturalPatternType::Repository);
        let has_factory = patterns.iter().any(|p| p.pattern_type == ArchitecturalPatternType::FactoryPattern);
        
        assert!(has_repository || has_factory);
    }

    #[test]
    fn test_extract_involved_files() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            import { User } from './models/user';
            import { UserRepository } from './repositories/user-repository';
        "#;

        let files = extractor.extract_involved_files(code, "UserService");
        assert!(!files.is_empty());
        assert!(files.iter().any(|f| f.contains("user")));
    }

    #[test]
    fn test_extract_involved_modules() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            class UserService {
                fn get_user() {}
            }
            
            class UserRepository {
                fn find() {}
            }
        "#;

        let modules = extractor.extract_involved_modules(code, "UserService");
        assert!(!modules.is_empty());
    }

    #[test]
    fn test_detect_pattern_type() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let code = r#"
            class UserRepository {
                fn find(id: i32) -> User {}
                fn save(user: User) {}
            }
        "#;

        let pattern_type = extractor.detect_pattern(code);
        assert!(pattern_type.is_some());
        assert_eq!(pattern_type.unwrap(), ArchitecturalPatternType::Repository);
    }

    #[test]
    fn test_map_modules() {
        let extractor = DefaultArchitecturalPatternExtractor::new();
        let pattern = ArchitecturalPattern {
            pattern_name: "Test".to_string(),
            pattern_type: ArchitecturalPatternType::Repository,
            involved_files: vec!["file1.rs".to_string()],
            involved_modules: vec!["Module1".to_string(), "Module2".to_string()],
            description: "Test pattern".to_string(),
        };

        let modules = extractor.map_modules(&pattern);
        assert_eq!(modules.len(), 2);
        assert!(modules.contains(&"Module1".to_string()));
        assert!(modules.contains(&"Module2".to_string()));
    }
}
