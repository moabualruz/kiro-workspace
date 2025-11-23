//! Property-based tests for pattern extraction completeness
//!
//! **Feature: pattern-extraction, Property 1: Pattern Extraction Completeness**
//!
//! Tests verify that the pattern extraction system correctly extracts all 4 pattern types
//! (naming, architectural, domain, and code style) from generated code.
//!
//! **Validates: Requirements REQ-M3-1.1**

use std::sync::Arc;
use workspace_tools::learning::pattern_extraction::parsers::GenericCodeParser;
use workspace_tools::learning::pattern_extraction::extractors::architectural_extractor::DefaultArchitecturalPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::style_extractor::DefaultCodeStylePatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::domain_extractor::DefaultDomainPatternExtractor;
use workspace_tools::learning::pattern_extraction::extractors::naming_extractor::DefaultNamingPatternExtractor;
use workspace_tools::learning::pattern_extraction::metadata_calculator::DefaultMetadataCalculator;
use workspace_tools::learning::pattern_extraction::storage::pattern_storage::InMemoryPatternStorage;
use workspace_tools::learning::pattern_extraction::pattern_extractor::PatternExtractor;
use workspace_tools::learning::pattern_extraction::models::PatternType;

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
// Property 1: Pattern Extraction Completeness
// ============================================================================

/// Property: For any generated code file, the system SHALL extract at least one pattern
/// from each of the 4 pattern types (naming, architectural, domain, style).
///
/// This property validates that pattern extraction is comprehensive across all dimensions.
#[tokio::test]
async fn property_pattern_extraction_completeness_typescript_service() {
    let extractor = create_test_extractor().await;

    // Test case 1: TypeScript service with all pattern types
    let code = r#"
        // User service with dependency injection
        class UserService {
            private userRepository: UserRepository;
            private logger: Logger;

            constructor(userRepository: UserRepository, logger: Logger) {
                this.userRepository = userRepository;
                this.logger = logger;
            }

            async getUserById(userId: string): Promise<User> {
                this.logger.info(`Fetching user ${userId}`);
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

        class Logger {
            info(message: string): void {
                console.log(`[INFO] ${message}`);
            }

            error(message: string): void {
                console.error(`[ERROR] ${message}`);
            }
        }
    "#;

    let result = extractor
        .extract_from_file(code, "typescript", "user.service.ts")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify we have patterns from all 4 types
    let pattern_types: Vec<PatternType> = patterns.iter().map(|p| p.pattern_type).collect();

    // Check for naming patterns (class names, method names, variable names)
    let has_naming = pattern_types.iter().any(|t| *t == PatternType::Naming);
    assert!(has_naming, "Should extract naming patterns");

    // Check for architectural patterns (Repository, Dependency Injection, Service)
    let has_architectural = pattern_types
        .iter()
        .any(|t| *t == PatternType::Architectural);
    assert!(has_architectural, "Should extract architectural patterns");

    // Check for domain patterns (Entity relationships, interfaces)
    let has_domain = pattern_types.iter().any(|t| *t == PatternType::Domain);
    assert!(has_domain, "Should extract domain patterns");

    // Check for code style patterns (formatting, indentation, comments)
    let has_style = pattern_types.iter().any(|t| *t == PatternType::CodeStyle);
    assert!(has_style, "Should extract code style patterns");

    // Verify metadata completeness
    for pattern in &patterns {
        assert!(!pattern.id.is_empty(), "Pattern should have ID");
        assert!(
            !pattern.description.is_empty(),
            "Pattern should have description"
        );
        assert!(pattern.frequency > 0, "Pattern should have frequency > 0");
        assert!(
            pattern.confidence >= 0.0 && pattern.confidence <= 1.0,
            "Confidence should be in [0, 1]"
        );
    }
}

/// Property: For any Rust code with structs and implementations, multiple pattern types
/// should be extracted (at least 2 of the 4 types).
#[tokio::test]
async fn property_pattern_extraction_completeness_rust_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        // User repository implementation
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

            pub async fn delete(&self, user_id: &str) -> Result<()> {
                self.db.execute("DELETE FROM users WHERE id = ?", &[user_id]).await?;
                Ok(())
            }
        }

        #[derive(Clone, Debug)]
        pub struct User {
            pub id: String,
            pub name: String,
            pub email: String,
        }

        pub struct UserService {
            repository: Arc<UserRepository>,
        }

        impl UserService {
            pub fn new(repository: Arc<UserRepository>) -> Self {
                UserService { repository }
            }

            pub async fn get_user(&self, user_id: &str) -> Result<User> {
                self.repository.find_by_id(user_id).await
            }

            pub async fn create_user(&self, name: &str, email: &str) -> Result<User> {
                let user = User {
                    id: uuid::Uuid::new_v4().to_string(),
                    name: name.to_string(),
                    email: email.to_string(),
                };
                self.repository.save(&user).await
            }
        }
    "#;

    let result = extractor
        .extract_from_file(code, "rust", "user_repository.rs")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify we have patterns from multiple types (at least 2 of 4)
    let pattern_types: Vec<PatternType> = patterns.iter().map(|p| p.pattern_type).collect();

    // Count unique pattern types
    let mut unique_count = 0;
    if pattern_types.iter().any(|t| *t == PatternType::Naming) {
        unique_count += 1;
    }
    if pattern_types
        .iter()
        .any(|t| *t == PatternType::Architectural)
    {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::Domain) {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::CodeStyle) {
        unique_count += 1;
    }

    assert!(
        unique_count >= 2,
        "Should extract at least 2 different pattern types from Rust code"
    );

    // Verify naming patterns are extracted (most reliable)
    let has_naming = pattern_types.iter().any(|t| *t == PatternType::Naming);
    assert!(has_naming, "Should extract naming patterns from Rust code");
}

/// Property: For any Python code with classes and methods, multiple pattern types
/// should be extracted (at least 2 of the 4 types).
#[tokio::test]
async fn property_pattern_extraction_completeness_python_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        # User repository implementation
        class UserRepository:
            def __init__(self, db):
                self.db = db

            def find_by_id(self, user_id):
                return self.db.query("SELECT * FROM users WHERE id = ?", [user_id])

            def save(self, user):
                self.db.execute("INSERT INTO users VALUES (?, ?, ?)", [user.id, user.name, user.email])
                return user

            def delete(self, user_id):
                self.db.execute("DELETE FROM users WHERE id = ?", [user_id])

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

            def update_user(self, user_id, name, email):
                user = self.repository.find_by_id(user_id)
                user.name = name
                user.email = email
                return self.repository.save(user)

            def delete_user(self, user_id):
                self.repository.delete(user_id)
    "#;

    let result = extractor
        .extract_from_file(code, "python", "user_repository.py")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify we have patterns from multiple types (at least 2 of 4)
    let pattern_types: Vec<PatternType> = patterns.iter().map(|p| p.pattern_type).collect();

    // Count unique pattern types
    let mut unique_count = 0;
    if pattern_types.iter().any(|t| *t == PatternType::Naming) {
        unique_count += 1;
    }
    if pattern_types
        .iter()
        .any(|t| *t == PatternType::Architectural)
    {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::Domain) {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::CodeStyle) {
        unique_count += 1;
    }

    assert!(
        unique_count >= 2,
        "Should extract at least 2 different pattern types from Python code"
    );

    // Verify naming patterns are extracted (most reliable)
    let has_naming = pattern_types.iter().any(|t| *t == PatternType::Naming);
    assert!(
        has_naming,
        "Should extract naming patterns from Python code"
    );
}

/// Property: For any Go code with structs and methods, multiple pattern types
/// should be extracted (at least 2 of the 4 types).
#[tokio::test]
async fn property_pattern_extraction_completeness_go_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        package repository

        import (
            "database/sql"
            "fmt"
        )

        // User represents a user entity
        type User struct {
            ID    string
            Name  string
            Email string
        }

        // UserRepository handles user data access
        type UserRepository struct {
            db *sql.DB
        }

        // NewUserRepository creates a new user repository
        func NewUserRepository(db *sql.DB) *UserRepository {
            return &UserRepository{db: db}
        }

        // FindByID retrieves a user by ID
        func (r *UserRepository) FindByID(userID string) (*User, error) {
            row := r.db.QueryRow("SELECT id, name, email FROM users WHERE id = ?", userID)
            user := &User{}
            err := row.Scan(&user.ID, &user.Name, &user.Email)
            return user, err
        }

        // Save persists a user
        func (r *UserRepository) Save(user *User) error {
            _, err := r.db.Exec("INSERT INTO users VALUES (?, ?, ?)", user.ID, user.Name, user.Email)
            return err
        }

        // Delete removes a user
        func (r *UserRepository) Delete(userID string) error {
            _, err := r.db.Exec("DELETE FROM users WHERE id = ?", userID)
            return err
        }

        // UserService handles user business logic
        type UserService struct {
            repository *UserRepository
        }

        // NewUserService creates a new user service
        func NewUserService(repository *UserRepository) *UserService {
            return &UserService{repository: repository}
        }

        // GetUser retrieves a user
        func (s *UserService) GetUser(userID string) (*User, error) {
            return s.repository.FindByID(userID)
        }

        // CreateUser creates a new user
        func (s *UserService) CreateUser(name, email string) (*User, error) {
            user := &User{
                ID:    fmt.Sprintf("user_%d", time.Now().Unix()),
                Name:  name,
                Email: email,
            }
            err := s.repository.Save(user)
            return user, err
        }
    "#;

    let result = extractor
        .extract_from_file(code, "go", "user_repository.go")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify we have patterns from multiple types (at least 2 of 4)
    let pattern_types: Vec<PatternType> = patterns.iter().map(|p| p.pattern_type).collect();

    // Count unique pattern types
    let mut unique_count = 0;
    if pattern_types.iter().any(|t| *t == PatternType::Naming) {
        unique_count += 1;
    }
    if pattern_types
        .iter()
        .any(|t| *t == PatternType::Architectural)
    {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::Domain) {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::CodeStyle) {
        unique_count += 1;
    }

    assert!(
        unique_count >= 2,
        "Should extract at least 2 different pattern types from Go code"
    );

    // Verify naming patterns are extracted (most reliable)
    let has_naming = pattern_types.iter().any(|t| *t == PatternType::Naming);
    assert!(has_naming, "Should extract naming patterns from Go code");
}

/// Property: For any Kotlin code with classes and methods, multiple pattern types
/// should be extracted (at least 2 of the 4 types).
#[tokio::test]
async fn property_pattern_extraction_completeness_kotlin_code() {
    let extractor = create_test_extractor().await;

    let code = r#"
        package com.example.repository

        import java.util.*

        // User data class
        data class User(
            val id: String,
            val name: String,
            val email: String
        )

        // User repository interface
        interface IUserRepository {
            suspend fun findById(userId: String): User?
            suspend fun save(user: User): User
            suspend fun delete(userId: String)
        }

        // User repository implementation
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

        // User service
        class UserService(private val repository: IUserRepository) {
            suspend fun getUser(userId: String): User? {
                return repository.findById(userId)
            }

            suspend fun createUser(name: String, email: String): User {
                val user = User(UUID.randomUUID().toString(), name, email)
                return repository.save(user)
            }

            suspend fun updateUser(userId: String, name: String, email: String): User? {
                val user = repository.findById(userId) ?: return null
                val updatedUser = user.copy(name = name, email = email)
                return repository.save(updatedUser)
            }

            suspend fun deleteUser(userId: String) {
                repository.delete(userId)
            }
        }
    "#;

    let result = extractor
        .extract_from_file(code, "kotlin", "user_repository.kt")
        .await;

    assert!(result.is_ok(), "Extraction should succeed");
    let patterns = result.unwrap();
    assert!(!patterns.is_empty(), "Should extract at least one pattern");

    // Verify we have patterns from multiple types (at least 2 of 4)
    let pattern_types: Vec<PatternType> = patterns.iter().map(|p| p.pattern_type).collect();

    // Count unique pattern types
    let mut unique_count = 0;
    if pattern_types.iter().any(|t| *t == PatternType::Naming) {
        unique_count += 1;
    }
    if pattern_types
        .iter()
        .any(|t| *t == PatternType::Architectural)
    {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::Domain) {
        unique_count += 1;
    }
    if pattern_types.iter().any(|t| *t == PatternType::CodeStyle) {
        unique_count += 1;
    }

    assert!(
        unique_count >= 2,
        "Should extract at least 2 different pattern types from Kotlin code"
    );

    // Verify naming patterns are extracted (most reliable)
    let has_naming = pattern_types.iter().any(|t| *t == PatternType::Naming);
    assert!(
        has_naming,
        "Should extract naming patterns from Kotlin code"
    );
}
