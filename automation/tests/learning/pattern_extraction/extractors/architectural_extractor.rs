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

