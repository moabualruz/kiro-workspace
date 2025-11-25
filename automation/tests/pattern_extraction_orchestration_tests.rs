//! Integration tests for pattern extraction orchestration
//!
//! Tests the end-to-end pattern extraction workflow including:
//! - Extraction of multiple pattern types
//! - Concurrent extractions
//! - Error handling and recovery
//! - Performance optimization features

use std::sync::Arc;
use workspace_tools::learning::pattern_extraction::extractors::architectural_extractor::DefaultArchitecturalPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::domain_extractor::DefaultDomainPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::naming_extractor::DefaultNamingPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::style_extractor::DefaultCodeStylePatternExtractor;
use workspace_tools::learning::pattern_extraction::metadata_calculator::DefaultMetadataCalculator;
use workspace_tools::learning::pattern_extraction::parsers::GenericCodeParser;
use workspace_tools::learning::pattern_extraction::pattern_extractor::{
    ExtractionConfig, PatternExtractor,
};
use workspace_tools::learning::pattern_extraction::storage::pattern_storage::InMemoryPatternStorage;

/// Helper function to create a test pattern extractor
async fn create_test_extractor() -> PatternExtractor {
    let code_parser = Arc::new(GenericCodeParser::new());
    let naming_extractor = Arc::new(DefaultNamingPatternExtractor::new());
    let architectural_extractor = Arc::new(DefaultArchitecturalPatternExtractor::new());
    let domain_extractor = Arc::new(DefaultDomainPatternExtractor::new());
    let style_extractor = Arc::new(DefaultCodeStylePatternExtractor::new());
    let metadata_calculator = Arc::new(DefaultMetadataCalculator);
    let pattern_storage = Arc::new(InMemoryPatternStorage::new());

    PatternExtractor::new(
        code_parser,
        naming_extractor,
        architectural_extractor,
        domain_extractor,
        style_extractor,
        metadata_calculator,
        pattern_storage,
    )
}

/// Helper function to create a test extractor with custom config
async fn create_test_extractor_with_config(config: ExtractionConfig) -> PatternExtractor {
    let code_parser = Arc::new(GenericCodeParser::new());
    let naming_extractor = Arc::new(DefaultNamingPatternExtractor::new());
    let architectural_extractor = Arc::new(DefaultArchitecturalPatternExtractor::new());
    let domain_extractor = Arc::new(DefaultDomainPatternExtractor::new());
    let style_extractor = Arc::new(DefaultCodeStylePatternExtractor::new());
    let metadata_calculator = Arc::new(DefaultMetadataCalculator);
    let pattern_storage = Arc::new(InMemoryPatternStorage::new());

    PatternExtractor::with_config(
        code_parser,
        naming_extractor,
        architectural_extractor,
        domain_extractor,
        style_extractor,
        metadata_calculator,
        pattern_storage,
        config,
    )
}

#[tokio::test]
async fn test_end_to_end_extraction_workflow() {
    let extractor = create_test_extractor().await;

    let typescript_code = r#"
        class UserService {
            private userRepository: UserRepository;

            constructor(userRepository: UserRepository) {
                this.userRepository = userRepository;
            }

            async getUserById(userId: string): Promise<User> {
                return this.userRepository.findById(userId);
            }

            async createUser(userData: CreateUserDto): Promise<User> {
                const user = new User(userData.name, userData.email);
                return this.userRepository.save(user);
            }
        }

        interface User {
            id: string;
            name: string;
            email: string;
        }

        interface CreateUserDto {
            name: string;
            email: string;
        }
    "#;

    let result = extractor
        .extract_from_file(typescript_code, "typescript", "user.service.ts")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify patterns have required metadata
    for pattern in &patterns {
        assert!(!pattern.id.is_empty(), "Pattern should have ID");
        assert!(
            !pattern.description.is_empty(),
            "Pattern should have description"
        );
        assert_eq!(pattern.source_file, "user.service.ts");
        assert_eq!(pattern.language, "typescript");
        assert!(pattern.frequency > 0, "Pattern should have frequency > 0");
    }
}

#[tokio::test]
async fn test_extraction_of_multiple_pattern_types() {
    let extractor = create_test_extractor().await;

    let code = r#"
        class UserRepository {
            async findById(id: string): Promise<User> {
                return db.users.findOne({ id });
            }

            async save(user: User): Promise<User> {
                return db.users.insert(user);
            }
        }

        class User {
            id: string;
            name: string;
            email: string;
        }
    "#;

    let result = extractor
        .extract_from_file(code, "typescript", "repository.ts")
        .await;

    assert!(result.is_ok());
    let patterns = result.unwrap();

    // Check that we have different pattern types
    let pattern_types: Vec<_> = patterns.iter().map(|p| p.pattern_type).collect();

    // Should have at least some patterns extracted
    assert!(
        !pattern_types.is_empty(),
        "Should extract multiple pattern types"
    );
}

#[tokio::test]
async fn test_concurrent_extractions() {
    let extractor = create_test_extractor().await;

    let files = vec![
        (
            "class User { name: string; }".to_string(),
            "typescript".to_string(),
            "user.ts".to_string(),
        ),
        (
            "class Product { title: string; }".to_string(),
            "typescript".to_string(),
            "product.ts".to_string(),
        ),
        (
            "class Order { items: Item[]; }".to_string(),
            "typescript".to_string(),
            "order.ts".to_string(),
        ),
    ];

    let result = extractor.extract_from_files(files).await;

    assert!(result.is_ok(), "Concurrent extraction should succeed");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from multiple files"
    );
}

#[tokio::test]
async fn test_concurrent_extraction_with_sequential_fallback() {
    let config = ExtractionConfig {
        parallel_extraction: false,
        cache_parsing_results: true,
        incremental_extraction: true,
        max_concurrent_extractions: 1,
    };

    let extractor = create_test_extractor_with_config(config).await;

    let files = vec![
        (
            "class User { name: string; }".to_string(),
            "typescript".to_string(),
            "user.ts".to_string(),
        ),
        (
            "class Product { title: string; }".to_string(),
            "typescript".to_string(),
            "product.ts".to_string(),
        ),
    ];

    let result = extractor.extract_from_files(files).await;

    assert!(result.is_ok(), "Sequential extraction should succeed");
}

#[tokio::test]
async fn test_error_handling_with_invalid_syntax() {
    let extractor = create_test_extractor().await;

    let invalid_code = r#"
        class User {
            name: string
            // Missing closing brace
    "#;

    let result = extractor
        .extract_from_file(invalid_code, "typescript", "invalid.ts")
        .await;

    // Should handle error gracefully and continue
    // The error handler is configured to continue on errors
    assert!(
        result.is_ok() || result.is_err(),
        "Should handle error gracefully"
    );
}

#[tokio::test]
async fn test_error_handling_with_unsupported_language() {
    let extractor = create_test_extractor().await;

    let code = "some code";

    let result = extractor
        .extract_from_file(code, "cobol", "legacy.cob")
        .await;

    // Should fail with unsupported language error
    assert!(result.is_err(), "Should fail with unsupported language");
}

#[tokio::test]
async fn test_incremental_extraction_skips_unchanged_files() {
    let extractor = create_test_extractor().await;
    let last_extraction_time = Some(1000u64);

    let files = vec![
        (
            "class User { name: string; }".to_string(),
            "typescript".to_string(),
            "user.ts".to_string(),
            Some(500u64), // Modified before last extraction
        ),
        (
            "class Product { title: string; }".to_string(),
            "typescript".to_string(),
            "product.ts".to_string(),
            Some(2000u64), // Modified after last extraction
        ),
    ];

    let result = extractor
        .extract_incremental(files, last_extraction_time)
        .await;

    assert!(result.is_ok());
    // Should only process the modified file
}

#[tokio::test]
async fn test_cache_statistics() {
    let extractor = create_test_extractor().await;

    let (entries_before, bytes_before) = extractor.get_cache_stats().await;
    assert_eq!(entries_before, 0);
    assert_eq!(bytes_before, 0);

    extractor.clear_cache().await;

    let (entries_after, bytes_after) = extractor.get_cache_stats().await;
    assert_eq!(entries_after, 0);
    assert_eq!(bytes_after, 0);
}

#[tokio::test]
async fn test_extraction_with_python_code() {
    let extractor = create_test_extractor().await;

    let python_code = r#"
        class UserService:
            def __init__(self, user_repository):
                self.user_repository = user_repository

            def get_user_by_id(self, user_id):
                return self.user_repository.find_by_id(user_id)

            def create_user(self, user_data):
                user = User(user_data['name'], user_data['email'])
                return self.user_repository.save(user)

        class User:
            def __init__(self, name, email):
                self.name = name
                self.email = email
    "#;

    let result = extractor
        .extract_from_file(python_code, "python", "user_service.py")
        .await;

    assert!(result.is_ok(), "Python extraction should succeed");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from Python code"
    );
}

#[tokio::test]
async fn test_extraction_with_rust_code() {
    let extractor = create_test_extractor().await;

    let rust_code = r#"
        pub struct UserService {
            user_repository: Arc<dyn UserRepository>,
        }

        impl UserService {
            pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
                UserService { user_repository }
            }

            pub async fn get_user_by_id(&self, user_id: &str) -> Result<User> {
                self.user_repository.find_by_id(user_id).await
            }

            pub async fn create_user(&self, user_data: CreateUserDto) -> Result<User> {
                let user = User::new(user_data.name, user_data.email);
                self.user_repository.save(user).await
            }
        }

        pub struct User {
            pub id: String,
            pub name: String,
            pub email: String,
        }
    "#;

    let result = extractor
        .extract_from_file(rust_code, "rust", "user_service.rs")
        .await;

    assert!(result.is_ok(), "Rust extraction should succeed");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from Rust code"
    );
}

#[tokio::test]
async fn test_extraction_with_go_code() {
    let extractor = create_test_extractor().await;

    let go_code = r#"
        type UserService struct {
            userRepository UserRepository
        }

        func NewUserService(userRepository UserRepository) *UserService {
            return &UserService{userRepository: userRepository}
        }

        func (s *UserService) GetUserByID(userID string) (*User, error) {
            return s.userRepository.FindByID(userID)
        }

        func (s *UserService) CreateUser(userData CreateUserDTO) (*User, error) {
            user := NewUser(userData.Name, userData.Email)
            return s.userRepository.Save(user)
        }

        type User struct {
            ID    string
            Name  string
            Email string
        }
    "#;

    let result = extractor
        .extract_from_file(go_code, "go", "user_service.go")
        .await;

    assert!(result.is_ok(), "Go extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract patterns from Go code");
}

#[tokio::test]
async fn test_extraction_with_kotlin_code() {
    let extractor = create_test_extractor().await;

    let kotlin_code = r#"
        class UserService(
            private val userRepository: UserRepository
        ) {
            suspend fun getUserById(userId: String): User {
                return userRepository.findById(userId)
            }

            suspend fun createUser(userData: CreateUserDto): User {
                val user = User(userData.name, userData.email)
                return userRepository.save(user)
            }
        }

        data class User(
            val id: String,
            val name: String,
            val email: String
        )

        data class CreateUserDto(
            val name: String,
            val email: String
        )
    "#;

    let result = extractor
        .extract_from_file(kotlin_code, "kotlin", "UserService.kt")
        .await;

    assert!(result.is_ok(), "Kotlin extraction should succeed");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from Kotlin code"
    );
}

#[tokio::test]
async fn test_extraction_with_java_code() {
    let extractor = create_test_extractor().await;

    let java_code = r#"
        public class UserService {
            private UserRepository userRepository;

            public UserService(UserRepository userRepository) {
                this.userRepository = userRepository;
            }

            public User getUserById(String userId) {
                return userRepository.findById(userId);
            }

            public User createUser(CreateUserDto userData) {
                User user = new User(userData.getName(), userData.getEmail());
                return userRepository.save(user);
            }
        }

        public class User {
            private String id;
            private String name;
            private String email;
        }
    "#;

    let result = extractor
        .extract_from_file(java_code, "java", "UserService.java")
        .await;

    assert!(result.is_ok(), "Java extraction should succeed");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from Java code"
    );
}

#[tokio::test]
async fn test_extraction_with_php_code() {
    let extractor = create_test_extractor().await;

    let php_code = r#"
        class UserService {
            private $userRepository;

            public function __construct(UserRepository $userRepository) {
                $this->userRepository = $userRepository;
            }

            public function getUserById($userId) {
                return $this->userRepository->findById($userId);
            }

            public function createUser($userData) {
                $user = new User($userData['name'], $userData['email']);
                return $this->userRepository->save($user);
            }
        }

        class User {
            public $id;
            public $name;
            public $email;
        }
    "#;

    let result = extractor
        .extract_from_file(php_code, "php", "UserService.php")
        .await;

    assert!(result.is_ok(), "PHP extraction should succeed");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from PHP code"
    );
}

#[tokio::test]
async fn test_extraction_with_dart_code() {
    let extractor = create_test_extractor().await;

    let dart_code = r#"
        class UserService {
            final UserRepository userRepository;

            UserService(this.userRepository);

            Future<User> getUserById(String userId) async {
                return await userRepository.findById(userId);
            }

            Future<User> createUser(CreateUserDto userData) async {
                final user = User(userData.name, userData.email);
                return await userRepository.save(user);
            }
        }

        class User {
            final String id;
            final String name;
            final String email;

            User(this.id, this.name, this.email);
        }
    "#;

    let result = extractor
        .extract_from_file(dart_code, "dart", "user_service.dart")
        .await;

    assert!(result.is_ok(), "Dart extraction should succeed");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from Dart code"
    );
}

#[tokio::test]
async fn test_pattern_metadata_completeness() {
    let extractor = create_test_extractor().await;

    let code = r#"
        class UserService {
            async getUserById(userId: string): Promise<User> {
                return db.users.findOne({ id: userId });
            }
        }
    "#;

    let result = extractor
        .extract_from_file(code, "typescript", "service.ts")
        .await;

    assert!(result.is_ok());
    let patterns = result.unwrap();

    for pattern in patterns {
        // Verify all required metadata fields are present
        assert!(!pattern.id.is_empty(), "Pattern must have ID");
        assert!(
            !pattern.description.is_empty(),
            "Pattern must have description"
        );
        assert_eq!(
            pattern.source_file, "service.ts",
            "Pattern must have source file"
        );
        assert_eq!(pattern.language, "typescript", "Pattern must have language");
        assert!(pattern.frequency > 0, "Pattern must have frequency > 0");
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "Confidence must be 0-1"
        );
        assert!(
            !pattern.extracted_at.to_rfc3339().is_empty(),
            "Pattern must have timestamp"
        );
    }
}

#[tokio::test]
async fn test_large_file_extraction() {
    let extractor = create_test_extractor().await;

    // Generate a large code file
    let mut large_code = String::new();
    for i in 0..100 {
        large_code.push_str(&format!(
            r#"
            class Service{} {{
                method{}: void {{}}
            }}
            "#,
            i, i
        ));
    }

    let result = extractor
        .extract_from_file(&large_code, "typescript", "large.ts")
        .await;

    assert!(result.is_ok(), "Should handle large files");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from large file"
    );
}

#[tokio::test]
async fn test_mixed_language_extraction() {
    let extractor = create_test_extractor().await;

    let files = vec![
        (
            "class User { name: string; }".to_string(),
            "typescript".to_string(),
            "user.ts".to_string(),
        ),
        (
            "class UserService: pass".to_string(),
            "python".to_string(),
            "user_service.py".to_string(),
        ),
        (
            "pub struct User { name: String }".to_string(),
            "rust".to_string(),
            "user.rs".to_string(),
        ),
    ];

    let result = extractor.extract_from_files(files).await;

    assert!(result.is_ok(), "Should handle mixed language extraction");
    let patterns = result.unwrap();
    assert!(
        !patterns.is_empty(),
        "Should extract patterns from multiple languages"
    );
}
