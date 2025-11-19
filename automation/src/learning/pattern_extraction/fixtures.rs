//! Test fixtures for pattern extraction

use crate::learning::pattern_extraction::models::*;
use chrono::Utc;

/// Sample TypeScript code for testing
pub fn sample_typescript_code() -> &'static str {
    r#"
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
"#
}

/// Sample Python code for testing
pub fn sample_python_code() -> &'static str {
    r#"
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
"#
}

/// Sample Rust code for testing
pub fn sample_rust_code() -> &'static str {
    r#"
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
"#
}

/// Create a sample extracted pattern for testing
pub fn create_sample_pattern(pattern_type: PatternType) -> ExtractedPattern {
    ExtractedPattern {
        id: uuid::Uuid::new_v4().to_string(),
        pattern_type,
        description: "Sample pattern for testing".to_string(),
        source_file: "src/services/user.service.ts".to_string(),
        source_location: CodeLocation {
            line: 1,
            column: 0,
            end_line: 10,
            end_column: 0,
        },
        frequency: 1,
        confidence: 0.5,
        metadata: serde_json::json!({}),
        extracted_at: Utc::now(),
        language: "typescript".to_string(),
    }
}

/// Create a sample naming pattern for testing
pub fn create_sample_naming_pattern() -> NamingPattern {
    NamingPattern {
        identifier_name: "UserService".to_string(),
        identifier_type: IdentifierType::Class,
        naming_convention: NamingConvention::PascalCase,
        context: "class definition".to_string(),
    }
}

/// Create a sample architectural pattern for testing
pub fn create_sample_architectural_pattern() -> ArchitecturalPattern {
    ArchitecturalPattern {
        pattern_name: "Repository Pattern".to_string(),
        pattern_type: ArchitecturalPatternType::Repository,
        involved_files: vec![
            "src/services/user.service.ts".to_string(),
            "src/repositories/user.repository.ts".to_string(),
        ],
        involved_modules: vec!["services".to_string(), "repositories".to_string()],
        description: "Repository pattern for data access".to_string(),
    }
}

/// Create a sample domain pattern for testing
pub fn create_sample_domain_pattern() -> DomainPattern {
    DomainPattern {
        pattern_name: "Entity Relationship".to_string(),
        pattern_type: DomainPatternType::EntityRelationship,
        entity_references: vec!["User".to_string(), "UserProfile".to_string()],
        relationships: vec![EntityRelationship {
            from_entity: "User".to_string(),
            to_entity: "UserProfile".to_string(),
            relationship_type: RelationshipType::OneToOne,
            cardinality: Cardinality::One,
        }],
        description: "One-to-one relationship between User and UserProfile".to_string(),
    }
}

/// Create a sample style pattern for testing
pub fn create_sample_style_pattern() -> CodeStylePattern {
    CodeStylePattern {
        pattern_name: "Indentation Style".to_string(),
        pattern_type: StylePatternType::IndentationStyle,
        language: "typescript".to_string(),
        style_guide_reference: Some("TypeScript Style Guide".to_string()),
        description: "2-space indentation".to_string(),
    }
}

/// Create a test pattern storage with in-memory implementation
#[cfg(test)]
pub fn create_test_pattern_storage() -> crate::learning::pattern_extraction::InMemoryPatternStorage {
    use crate::learning::pattern_extraction::InMemoryPatternStorage;
    InMemoryPatternStorage::new()
}

/// Create a test pattern extractor with mock implementations
#[cfg(test)]
pub async fn create_test_pattern_extractor() -> crate::learning::pattern_extraction::PatternExtractor {
    use crate::learning::pattern_extraction::{
        DefaultNamingPatternExtractor, DefaultArchitecturalPatternExtractor,
        DefaultDomainPatternExtractor, DefaultCodeStylePatternExtractor,
        DefaultMetadataCalculator, InMemoryPatternStorage,
    };
    use crate::learning::pattern_extraction::parsers::GenericCodeParser;
    use std::sync::Arc;

    let code_parser = Arc::new(GenericCodeParser::new());
    let naming_extractor = Arc::new(DefaultNamingPatternExtractor::new());
    let architectural_extractor = Arc::new(DefaultArchitecturalPatternExtractor::new());
    let domain_extractor = Arc::new(DefaultDomainPatternExtractor::new());
    let style_extractor = Arc::new(DefaultCodeStylePatternExtractor::new());
    let metadata_calculator = Arc::new(DefaultMetadataCalculator);
    let pattern_storage = Arc::new(InMemoryPatternStorage::new());

    crate::learning::pattern_extraction::PatternExtractor::new(
        code_parser,
        naming_extractor,
        architectural_extractor,
        domain_extractor,
        style_extractor,
        metadata_calculator,
        pattern_storage,
    )
}
