//! Property-based tests for pattern extraction metadata accuracy
//!
//! **Feature: pattern-extraction, Property 2: Metadata Accuracy**
//!
//! Tests verify that extracted patterns include complete and accurate metadata:
//! - Frequency count (≥ 1)
//! - Confidence score (0-1)
//! - Source file reference
//! - Language information
//!
//! **Validates: Requirements REQ-M3-1.2**

use std::sync::Arc;
use workspace_tools::learning::pattern_extraction::extractors::architectural_extractor::DefaultArchitecturalPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::domain_extractor::DefaultDomainPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::naming_extractor::DefaultNamingPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::style_extractor::DefaultCodeStylePatternExtractor;
use workspace_tools::learning::pattern_extraction::metadata_calculator::DefaultMetadataCalculator;
use workspace_tools::learning::pattern_extraction::parsers::GenericCodeParser;
use workspace_tools::learning::pattern_extraction::pattern_extractor::PatternExtractor;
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

// ============================================================================
// Property 2: Metadata Accuracy
// ============================================================================

/// Property: For any extracted pattern, the metadata SHALL include:
/// - Frequency count (≥ 1)
/// - Confidence score (0-1)
/// - Source file reference
/// - Language information
///
/// This property validates that all extracted patterns have complete metadata.
#[tokio::test]
async fn property_metadata_accuracy_typescript_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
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

        class UserRepository {
            async findById(id: string): Promise<User> {
                return db.users.findOne({ id });
            }

            async save(user: User): Promise<User> {
                return db.users.insert(user);
            }
        }
    "#;

    let result = extractor
        .extract_from_file(code, "typescript", "user.service.ts")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify metadata completeness for each pattern
    for pattern in &patterns {
        // Verify ID is present and non-empty
        assert!(!pattern.id.is_empty(), "Pattern should have non-empty ID");

        // Verify description is present and non-empty
        assert!(
            !pattern.description.is_empty(),
            "Pattern should have non-empty description"
        );

        // Verify frequency is valid (≥ 1)
        assert!(
            pattern.frequency >= 1,
            "Pattern frequency should be ≥ 1, got {}",
            pattern.frequency
        );

        // Verify confidence is in valid range [0, 1]
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "Pattern confidence should be in [0, 1], got {}",
            pattern.confidence
        );

        // Verify source file is present and non-empty
        assert!(
            !pattern.source_file.is_empty(),
            "Pattern should have non-empty source file"
        );
        assert_eq!(
            pattern.source_file, "user.service.ts",
            "Source file should match"
        );

        // Verify language is present and non-empty
        assert!(
            !pattern.language.is_empty(),
            "Pattern should have non-empty language"
        );
        assert_eq!(pattern.language, "typescript", "Language should match");

        // Verify source location is valid
        assert!(
            pattern.source_location.line > 0 || pattern.source_location.column > 0,
            "Source location should have valid line or column"
        );

        // Verify metadata JSON is present
        assert!(!pattern.metadata.is_null(), "Pattern should have metadata");
    }
}

/// Property: For any Rust code, extracted patterns should have accurate metadata
/// including frequency, confidence, source file, and language.
#[tokio::test]
async fn property_metadata_accuracy_rust_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        pub struct UserRepository {
            db: Arc<Database>,
        }

        impl UserRepository {
            pub fn new(db: Arc<Database>) -> Self {
                UserRepository { db }
            }

            pub async fn find_by_id(&self, user_id: &str) -> Result<User> {
                self.db.query("SELECT * FROM users WHERE id = ?", &[user_id]).await
            }

            pub async fn save(&self, user: &User) -> Result<User> {
                self.db.execute("INSERT INTO users VALUES (?, ?, ?)", &[&user.id, &user.name, &user.email]).await?;
                Ok(user.clone())
            }
        }

        pub struct User {
            pub id: String,
            pub name: String,
            pub email: String,
        }
    "#;

    let result = extractor
        .extract_from_file(code, "rust", "user_repository.rs")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify metadata completeness for each pattern
    for pattern in &patterns {
        assert!(!pattern.id.is_empty(), "Pattern should have non-empty ID");
        assert!(
            !pattern.description.is_empty(),
            "Pattern should have non-empty description"
        );
        assert!(pattern.frequency >= 1, "Pattern frequency should be ≥ 1");
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "Pattern confidence should be in [0, 1]"
        );
        assert_eq!(
            pattern.source_file, "user_repository.rs",
            "Source file should match"
        );
        assert_eq!(pattern.language, "rust", "Language should match");
        assert!(
            pattern.source_location.line > 0 || pattern.source_location.column > 0,
            "Source location should have valid line or column"
        );
    }
}

/// Property: For any Python code, extracted patterns should have accurate metadata.
#[tokio::test]
async fn property_metadata_accuracy_python_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        class UserRepository:
            def __init__(self, db):
                self.db = db

            def find_by_id(self, user_id):
                return self.db.query("SELECT * FROM users WHERE id = ?", [user_id])

            def save(self, user):
                self.db.execute("INSERT INTO users VALUES (?, ?, ?)", [user.id, user.name, user.email])
                return user

        class User:
            def __init__(self, id, name, email):
                self.id = id
                self.name = name
                self.email = email

        class UserService:
            def __init__(self, repository):
                self.repository = repository

            def get_user(self, user_id):
                return self.repository.find_by_id(user_id)

            def create_user(self, name, email):
                user = User(uuid.uuid4(), name, email)
                return self.repository.save(user)
    "#;

    let result = extractor
        .extract_from_file(code, "python", "user_repository.py")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify metadata completeness for each pattern
    for pattern in &patterns {
        assert!(!pattern.id.is_empty(), "Pattern should have non-empty ID");
        assert!(
            !pattern.description.is_empty(),
            "Pattern should have non-empty description"
        );
        assert!(pattern.frequency >= 1, "Pattern frequency should be ≥ 1");
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "Pattern confidence should be in [0, 1]"
        );
        assert_eq!(
            pattern.source_file, "user_repository.py",
            "Source file should match"
        );
        assert_eq!(pattern.language, "python", "Language should match");
        assert!(
            pattern.source_location.line > 0 || pattern.source_location.column > 0,
            "Source location should have valid line or column"
        );
    }
}

/// Property: For any Go code, extracted patterns should have accurate metadata.
#[tokio::test]
async fn property_metadata_accuracy_go_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        package repository

        type User struct {
            ID    string
            Name  string
            Email string
        }

        type UserRepository struct {
            db *sql.DB
        }

        func NewUserRepository(db *sql.DB) *UserRepository {
            return &UserRepository{db: db}
        }

        func (r *UserRepository) FindByID(userID string) (*User, error) {
            row := r.db.QueryRow("SELECT id, name, email FROM users WHERE id = ?", userID)
            user := &User{}
            err := row.Scan(&user.ID, &user.Name, &user.Email)
            return user, err
        }

        func (r *UserRepository) Save(user *User) error {
            _, err := r.db.Exec("INSERT INTO users VALUES (?, ?, ?)", user.ID, user.Name, user.Email)
            return err
        }

        type UserService struct {
            repository *UserRepository
        }

        func NewUserService(repository *UserRepository) *UserService {
            return &UserService{repository: repository}
        }

        func (s *UserService) GetUser(userID string) (*User, error) {
            return s.repository.FindByID(userID)
        }
    "#;

    let result = extractor
        .extract_from_file(code, "go", "user_repository.go")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify metadata completeness for each pattern
    for pattern in &patterns {
        assert!(!pattern.id.is_empty(), "Pattern should have non-empty ID");
        assert!(
            !pattern.description.is_empty(),
            "Pattern should have non-empty description"
        );
        assert!(pattern.frequency >= 1, "Pattern frequency should be ≥ 1");
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "Pattern confidence should be in [0, 1]"
        );
        assert_eq!(
            pattern.source_file, "user_repository.go",
            "Source file should match"
        );
        assert_eq!(pattern.language, "go", "Language should match");
        assert!(
            pattern.source_location.line > 0 || pattern.source_location.column > 0,
            "Source location should have valid line or column"
        );
    }
}

/// Property: For any Kotlin code, extracted patterns should have accurate metadata.
#[tokio::test]
async fn property_metadata_accuracy_kotlin_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        package com.example.repository

        data class User(
            val id: String,
            val name: String,
            val email: String
        )

        interface IUserRepository {
            suspend fun findById(userId: String): User?
            suspend fun save(user: User): User
            suspend fun delete(userId: String)
        }

        class UserRepository(private val db: Database) : IUserRepository {
            override suspend fun findById(userId: String): User? {
                return db.query("SELECT * FROM users WHERE id = ?", listOf(userId)).firstOrNull()
            }

            override suspend fun save(user: User): User {
                db.execute("INSERT INTO users VALUES (?, ?, ?)", listOf(user.id, user.name, user.email))
                return user
            }

            override suspend fun delete(userId: String) {
                db.execute("DELETE FROM users WHERE id = ?", listOf(userId))
            }
        }

        class UserService(private val repository: IUserRepository) {
            suspend fun getUser(userId: String): User? {
                return repository.findById(userId)
            }

            suspend fun createUser(name: String, email: String): User {
                val user = User(UUID.randomUUID().toString(), name, email)
                return repository.save(user)
            }
        }
    "#;

    let result = extractor
        .extract_from_file(code, "kotlin", "user_repository.kt")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify metadata completeness for each pattern
    for pattern in &patterns {
        assert!(!pattern.id.is_empty(), "Pattern should have non-empty ID");
        assert!(
            !pattern.description.is_empty(),
            "Pattern should have non-empty description"
        );
        assert!(pattern.frequency >= 1, "Pattern frequency should be ≥ 1");
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "Pattern confidence should be in [0, 1]"
        );
        assert_eq!(
            pattern.source_file, "user_repository.kt",
            "Source file should match"
        );
        assert_eq!(pattern.language, "kotlin", "Language should match");
        assert!(
            pattern.source_location.line > 0 || pattern.source_location.column > 0,
            "Source location should have valid line or column"
        );
    }
}

/// Property: Metadata consistency - patterns extracted from the same file
/// should have consistent source file and language information.
#[tokio::test]
async fn property_metadata_consistency_same_file() {
    let extractor = create_test_extractor().await;

    let code = r#"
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

            async updateUser(userId: string, userData: UpdateUserDto): Promise<User> {
                const user = await this.userRepository.findById(userId);
                user.name = userData.name;
                return this.userRepository.save(user);
            }

            async deleteUser(userId: string): Promise<void> {
                await this.userRepository.delete(userId);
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

        interface UpdateUserDto {
            name?: string;
            email?: string;
        }

        class UserRepository {
            async findById(id: string): Promise<User> {
                return db.users.findOne({ id });
            }

            async save(user: User): Promise<User> {
                return db.users.insert(user);
            }

            async delete(id: string): Promise<void> {
                await db.users.deleteOne({ id });
            }
        }
    "#;

    let result = extractor
        .extract_from_file(code, "typescript", "user.service.ts")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify all patterns have consistent source file and language
    for pattern in &patterns {
        assert_eq!(
            pattern.source_file, "user.service.ts",
            "All patterns should have same source file"
        );
        assert_eq!(
            pattern.language, "typescript",
            "All patterns should have same language"
        );
    }

    // Verify all patterns have valid metadata
    for pattern in &patterns {
        assert!(
            pattern.frequency >= 1,
            "All patterns should have frequency ≥ 1"
        );
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "All patterns should have confidence in [0, 1]"
        );
    }
}
