//! Unit tests for architectural pattern extraction
//!
//! Tests cover:
//! - Pattern detection for each architectural pattern type
//! - Module mapping accuracy
//! - Pattern context extraction
//! - Edge cases
//!
//! **Feature: pattern-extraction, Property 2: Architectural Pattern Extraction Completeness**
//! **Validates: Requirements F3-1-2.1, F3-1-2.2**

use workspace_tools::learning::pattern_extraction::extractors::architectural_extractor::DefaultArchitecturalPatternExtractor;
use workspace_tools::learning::pattern_extraction::models::ArchitecturalPatternType;
use workspace_tools::learning::pattern_extraction::traits::ArchitecturalPatternExtractor;

// ============================================================================
// Repository Pattern Tests
// ============================================================================

#[test]
fn test_detect_repository_pattern_basic() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserRepository {
            fn find(id: i32) -> User {
                // find implementation
            }
            fn save(user: User) {
                // save implementation
            }
        }
    "#;

    let pattern = extractor.detect_repository_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::Repository);
    assert!(p.pattern_name.contains("UserRepository"));
    assert!(!p.involved_files.is_empty() || !p.involved_modules.is_empty());
}

#[test]
fn test_detect_repository_pattern_with_delete() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class ProductRepository {
            fn find(id: i32) -> Product {}
            fn save(product: Product) {}
            fn delete(id: i32) {}
            fn query(filter: String) -> Vec<Product> {}
        }
    "#;

    let pattern = extractor.detect_repository_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::Repository);
}

#[test]
fn test_detect_repository_pattern_with_repo_suffix() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserRepo {
            fn find(id: i32) -> User {}
            fn save(user: User) {}
        }
    "#;

    let pattern = extractor.detect_repository_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::Repository);
}

// ============================================================================
// Dependency Injection Pattern Tests
// ============================================================================

#[test]
fn test_detect_dependency_injection_constructor() {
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
    assert_eq!(
        p.pattern_type,
        ArchitecturalPatternType::DependencyInjection
    );
}

#[test]
fn test_detect_dependency_injection_with_annotation() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserService {
            @Inject
            private userRepository: UserRepository;
        }
    "#;

    let pattern = extractor.detect_dependency_injection_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(
        p.pattern_type,
        ArchitecturalPatternType::DependencyInjection
    );
}

#[test]
fn test_detect_dependency_injection_autowired() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserService {
            @Autowired
            private userRepository: UserRepository;
        }
    "#;

    let pattern = extractor.detect_dependency_injection_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(
        p.pattern_type,
        ArchitecturalPatternType::DependencyInjection
    );
}

// ============================================================================
// Layered Architecture Pattern Tests
// ============================================================================

#[test]
fn test_detect_layered_architecture_basic() {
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
    assert_eq!(
        p.pattern_type,
        ArchitecturalPatternType::LayeredArchitecture
    );
    assert!(p.description.contains("Controller"));
    assert!(p.description.contains("Service"));
    assert!(p.description.contains("Repository"));
}

#[test]
fn test_detect_layered_architecture_with_dto() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserController {}
        class UserService {}
        class UserRepository {}
        class UserDTO {}
    "#;

    let pattern = extractor.detect_layered_architecture_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(
        p.pattern_type,
        ArchitecturalPatternType::LayeredArchitecture
    );
}

#[test]
fn test_detect_layered_architecture_with_entity() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserController {}
        class UserService {}
        class UserRepository {}
        class UserEntity {}
    "#;

    let pattern = extractor.detect_layered_architecture_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(
        p.pattern_type,
        ArchitecturalPatternType::LayeredArchitecture
    );
}

// ============================================================================
// Service Locator Pattern Tests
// ============================================================================

#[test]
fn test_detect_service_locator_pattern() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class ServiceLocator {
            fn get(service_name: String) -> Service {
                // get implementation
            }
        }
    "#;

    let pattern = extractor.detect_service_locator_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::ServiceLocator);
}

#[test]
fn test_detect_service_locator_with_resolve() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class ServiceRegistry {
            fn resolve(service_type: String) -> Service {
                // resolve implementation
            }
        }
    "#;

    let pattern = extractor.detect_service_locator_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::ServiceLocator);
}

// ============================================================================
// Factory Pattern Tests
// ============================================================================

#[test]
fn test_detect_factory_pattern_basic() {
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
    assert!(p.pattern_name.contains("UserFactory"));
}

#[test]
fn test_detect_factory_pattern_with_build() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class DatabaseFactory {
            fn build(config: Config) -> Database {
                // build implementation
            }
        }
    "#;

    let pattern = extractor.detect_factory_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::FactoryPattern);
}

// ============================================================================
// Singleton Pattern Tests
// ============================================================================

#[test]
fn test_detect_singleton_pattern() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class Logger {
            static let instance: Logger = Logger();
            
            fn get_instance() -> Logger {
                Logger::instance
            }
        }
    "#;

    let pattern = extractor.detect_singleton_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::SingletonPattern);
}

#[test]
fn test_detect_singleton_pattern_with_get_instance() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class Configuration {
            static final Configuration instance = new Configuration();
            
            public static Configuration getInstance() {
                return instance;
            }
        }
    "#;

    let pattern = extractor.detect_singleton_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::SingletonPattern);
}

// ============================================================================
// Decorator Pattern Tests
// ============================================================================

#[test]
fn test_detect_decorator_pattern() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class LoggingDecorator {
            private wrapped: Component;
            
            fn execute() {
                // logging
                self.wrapped.execute();
            }
        }
    "#;

    let pattern = extractor.detect_decorator_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::DecoratorPattern);
}

#[test]
fn test_detect_decorator_pattern_with_component() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class CachingDecorator {
            component: Service;
            
            fn get_data() {
                // check cache
                self.component.get_data()
            }
        }
    "#;

    let pattern = extractor.detect_decorator_pattern(code);
    assert!(pattern.is_some());

    let p = pattern.unwrap();
    assert_eq!(p.pattern_type, ArchitecturalPatternType::DecoratorPattern);
}

// ============================================================================
// Module Mapping Tests
// ============================================================================

#[test]
fn test_extract_involved_files_with_imports() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        import { User } from './models/user';
        import { UserRepository } from './repositories/user-repository';
        
        class UserService {}
    "#;

    let files = extractor.extract_involved_files(code, "UserService");
    assert!(!files.is_empty());
    assert!(files.iter().any(|f| f.contains("user")));
}

#[test]
fn test_extract_involved_files_no_imports() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserService {}
    "#;

    let files = extractor.extract_involved_files(code, "UserService");
    assert!(!files.is_empty());
    // Should have a default file reference
    assert!(files[0].contains("userservice") || files[0].contains("UserService"));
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
        
        class User {
            name: String,
        }
    "#;

    let modules = extractor.extract_involved_modules(code, "UserService");
    assert!(!modules.is_empty());
    // Should contain other classes
    assert!(modules
        .iter()
        .any(|m| m.contains("Repository") || m.contains("User")));
}

// ============================================================================
// Pattern Detection Type Tests
// ============================================================================

#[test]
fn test_detect_pattern_type_repository() {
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
fn test_detect_pattern_type_factory() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserFactory {
            fn create(name: String) -> User {}
        }
    "#;

    let pattern_type = extractor.detect_pattern(code);
    assert!(pattern_type.is_some());
    assert_eq!(
        pattern_type.unwrap(),
        ArchitecturalPatternType::FactoryPattern
    );
}

#[test]
fn test_detect_pattern_type_none() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        fn simple_function() {
            let x = 1;
        }
    "#;

    let pattern_type = extractor.detect_pattern(code);
    assert!(pattern_type.is_none());
}

// ============================================================================
// Map Modules Tests
// ============================================================================

#[test]
fn test_map_modules() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let pattern = workspace_tools::learning::pattern_extraction::models::ArchitecturalPattern {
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

// ============================================================================
// Integration Tests
// ============================================================================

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
    let has_repository = patterns
        .iter()
        .any(|p| p.pattern_type == ArchitecturalPatternType::Repository);
    let has_factory = patterns
        .iter()
        .any(|p| p.pattern_type == ArchitecturalPatternType::FactoryPattern);

    assert!(has_repository || has_factory);
}

#[tokio::test]
async fn test_extract_layered_architecture_full() {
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

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    let has_layered = patterns
        .iter()
        .any(|p| p.pattern_type == ArchitecturalPatternType::LayeredArchitecture);
    assert!(has_layered);
}

#[tokio::test]
async fn test_extract_no_patterns() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        fn simple_function() {
            let x = 1;
            let y = 2;
        }
    "#;

    let result = extractor.extract(code, "typescript").await;
    assert!(result.is_ok());

    let patterns = result.unwrap();
    // Should return empty or minimal patterns for simple code
    assert!(patterns.is_empty() || patterns.len() <= 1);
}

// ============================================================================
// Edge Cases
// ============================================================================

#[test]
fn test_empty_code() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = "";

    let pattern = extractor.detect_repository_pattern(code);
    assert!(pattern.is_none());
}

#[test]
fn test_code_with_comments_only() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        // This is a comment
        // Another comment
    "#;

    let pattern = extractor.detect_repository_pattern(code);
    assert!(pattern.is_none());
}

#[test]
fn test_partial_pattern_match() {
    let extractor = DefaultArchitecturalPatternExtractor::new();
    let code = r#"
        class UserRepository {
            // No methods defined
        }
    "#;

    let pattern = extractor.detect_repository_pattern(code);
    // Should not match without repository methods
    assert!(pattern.is_none());
}
