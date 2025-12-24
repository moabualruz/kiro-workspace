# Section 4: Infrastructure Layer

**Version**: 1.0.0  
**Last Updated**: 2025-12-24

> **Navigation**: [Previous: Application Layer](spec-03-application-layer.md) | [Index](spec.md) | [Next: Testing Strategy](spec-05-testing-strategy.md) | [Appendix](spec-appendix.md)

---

## 4. Infrastructure Layer

### 4.1 SurrealDB Repository Implementation

#### Requirements

**User Story**: As an infrastructure implementer, I want SurrealDB repositories that persist aggregates as documents while respecting domain boundaries.

**Acceptance Criteria**:

1. THE SurrealProjectRepository SHALL implement ProjectRepository trait
2. THE Repository SHALL store aggregates as documents (preserving DDD aggregate boundaries)
3. THE Repository SHALL use SurrealDB embedded mode with RocksDB backend for local-first operation
4. THE Repository SHALL handle database errors gracefully with typed error mapping
5. THE Repository SHALL support ACID transactions for multi-aggregate operations
6. THE Repository SHALL implement optimistic concurrency control via version field
7. THE Repository SHALL map SurrealDB errors to domain RepositoryError types
8. WHEN save operation fails due to version conflict, THE Repository SHALL return ConcurrencyError

#### Design

```rust
// crates/ricecoder-persistence/src/repositories/surreal_project_repository.rs

use async_trait::async_trait;
use surrealdb::{
    Surreal,
    engine::local::RocksDb,
    sql::Thing,
};
use ricecoder_domain::{
    aggregates::Project,
    value_objects::{ProjectId, ProjectName, ProjectPath},
    repositories::ProjectRepository,
    errors::RepositoryError,
};
use serde::{Deserialize, Serialize};

/// Document representation for SurrealDB storage
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProjectDocument {
    id: Thing,
    name: String,
    path: String,
    metadata: serde_json::Value,
    version: u64,
    created_at: String,
    updated_at: String,
}

pub struct SurrealProjectRepository {
    db: Surreal<RocksDb>,
    table: String,
}

impl SurrealProjectRepository {
    pub async fn new(db_path: &str) -> Result<Self, RepositoryError> {
        let db = Surreal::new::<RocksDb>(db_path)
            .await
            .map_err(|e| RepositoryError::ConnectionError(e.to_string()))?;
        
        // Select namespace and database
        db.use_ns("ricecoder").use_db("main")
            .await
            .map_err(|e| RepositoryError::ConnectionError(e.to_string()))?;
        
        Ok(Self {
            db,
            table: "projects".to_string(),
        })
    }
    
    /// Convert domain aggregate to document
    fn to_document(&self, project: &Project) -> Result<ProjectDocument, RepositoryError> {
        let metadata = serde_json::to_value(project.metadata())
            .map_err(|e| RepositoryError::SerializationError(e.to_string()))?;
        
        Ok(ProjectDocument {
            id: Thing::from((self.table.as_str(), project.id().as_str())),
            name: project.name().as_str().to_string(),
            path: project.path().as_path().display().to_string(),
            metadata,
            version: project.version(),
            created_at: project.created_at().to_rfc3339(),
            updated_at: project.updated_at().to_rfc3339(),
        })
    }
    
    /// Convert document to domain aggregate
    fn to_aggregate(&self, doc: ProjectDocument) -> Result<Project, RepositoryError> {
        let id = ProjectId::from_string(doc.id.id.to_string().as_str())
            .map_err(|e| RepositoryError::MappingError(e.to_string()))?;
        
        let name = ProjectName::new(doc.name)
            .map_err(|e| RepositoryError::MappingError(e.to_string()))?;
        
        let path = ProjectPath::new(doc.path)
            .map_err(|e| RepositoryError::MappingError(e.to_string()))?;
        
        let metadata = serde_json::from_value(doc.metadata)
            .map_err(|e| RepositoryError::DeserializationError(e.to_string()))?;
        
        Project::reconstitute(id, name, path, metadata, doc.version)
            .map_err(|e| RepositoryError::MappingError(e.to_string()))
    }
}

#[async_trait]
impl ProjectRepository for SurrealProjectRepository {
    async fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        let doc = self.to_document(project)?;
        let record_id = doc.id.clone();
        
        // Optimistic concurrency: check version before update
        let existing: Option<ProjectDocument> = self.db
            .select(&record_id)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        if let Some(existing_doc) = existing {
            if existing_doc.version != project.version().saturating_sub(1) {
                return Err(RepositoryError::ConcurrencyError(
                    format!("Version conflict: expected {}, found {}", 
                            project.version().saturating_sub(1), 
                            existing_doc.version)
                ));
            }
        }
        
        // Upsert with new version
        let _: Option<ProjectDocument> = self.db
            .upsert(&record_id)
            .content(doc)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        Ok(())
    }
    
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError> {
        let record_id = Thing::from((self.table.as_str(), id.as_str()));
        
        let doc: Option<ProjectDocument> = self.db
            .select(&record_id)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        match doc {
            Some(d) => Ok(Some(self.to_aggregate(d)?)),
            None => Ok(None),
        }
    }
    
    async fn find_by_name(&self, name: &ProjectName) -> Result<Option<Project>, RepositoryError> {
        let mut results = self.db
            .query("SELECT * FROM type::table($table) WHERE name = $name LIMIT 1")
            .bind(("table", self.table.as_str()))
            .bind(("name", name.as_str()))
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        let docs: Vec<ProjectDocument> = results
            .take(0)
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        match docs.into_iter().next() {
            Some(d) => Ok(Some(self.to_aggregate(d)?)),
            None => Ok(None),
        }
    }
    
    async fn delete(&self, id: &ProjectId) -> Result<(), RepositoryError> {
        let record_id = Thing::from((self.table.as_str(), id.as_str()));
        
        let _: Option<ProjectDocument> = self.db
            .delete(&record_id)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        Ok(())
    }
    
    async fn list_all(&self) -> Result<Vec<Project>, RepositoryError> {
        let docs: Vec<ProjectDocument> = self.db
            .select(&self.table)
            .await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        docs.into_iter()
            .map(|d| self.to_aggregate(d))
            .collect()
    }
}
```

**Database Initialization**:

```rust
// crates/ricecoder-persistence/src/database.rs

use surrealdb::{Surreal, engine::local::RocksDb};

pub async fn initialize_database(db_path: &str) -> Result<Surreal<RocksDb>, Box<dyn std::error::Error>> {
    let db = Surreal::new::<RocksDb>(db_path).await?;
    
    // Select namespace and database
    db.use_ns("ricecoder").use_db("main").await?;
    
    // Define schema with indexes (optional, SurrealDB is schemaless)
    db.query(r#"
        DEFINE INDEX idx_projects_name ON projects FIELDS name UNIQUE;
        DEFINE INDEX idx_projects_created ON projects FIELDS created_at;
    "#).await?;
    
    Ok(db)
}
```

**Transaction Support**:

```rust
// Multi-aggregate transaction example
impl SurrealProjectRepository {
    pub async fn save_with_session(
        &self, 
        project: &Project, 
        session: &Session
    ) -> Result<(), RepositoryError> {
        // SurrealDB transactions
        self.db.query("BEGIN TRANSACTION").await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        // Save project
        let project_doc = self.to_document(project)?;
        self.db.upsert(&project_doc.id).content(project_doc).await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        // Save session (assuming SessionDocument exists)
        // ... session save logic ...
        
        self.db.query("COMMIT TRANSACTION").await
            .map_err(|e| RepositoryError::DatabaseError(e.to_string()))?;
        
        Ok(())
    }
}
```

---

### 4.2 AI Provider Implementation

#### Requirements

**User Story**: As a provider integrator, I want AI provider implementations that abstract vendor-specific APIs behind a common interface.

**Acceptance Criteria**:

1. THE OpenAIProvider SHALL implement AiProvider trait
2. THE Provider SHALL handle API authentication securely
3. THE Provider SHALL implement retry logic with exponential backoff
4. THE Provider SHALL map provider-specific errors to domain ProviderError
5. THE Provider SHALL support streaming responses
6. THE Provider SHALL track token usage for billing
7. WHEN rate limit is hit, THE Provider SHALL wait and retry automatically

#### Design

```rust
// crates/ricecoder-providers/src/openai_provider.rs

use async_trait::async_trait;
use reqwest::Client;
use ricecoder_domain::{
    services::AiProvider,
    value_objects::{CompletionRequest, CompletionResponse},
    errors::ProviderError,
};
use serde::{Deserialize, Serialize};

pub struct OpenAIProvider {
    client: Client,
    api_key: String,
    base_url: String,
    model: String,
    max_retries: u32,
}

impl OpenAIProvider {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .expect("Failed to create HTTP client"),
            api_key,
            base_url: "https://api.openai.com/v1".to_string(),
            model,
            max_retries: 3,
        }
    }
    
    /// Map domain request to OpenAI API format
    fn to_api_request(&self, request: &CompletionRequest) -> OpenAIRequest {
        OpenAIRequest {
            model: self.model.clone(),
            messages: request.messages().iter()
                .map(|m| OpenAIMessage {
                    role: m.role().to_string(),
                    content: m.content().clone(),
                })
                .collect(),
            temperature: request.temperature(),
            max_tokens: request.max_tokens(),
        }
    }
    
    /// Map OpenAI API response to domain response
    fn from_api_response(&self, response: OpenAIResponse) -> Result<CompletionResponse, ProviderError> {
        let choice = response.choices.first()
            .ok_or(ProviderError::EmptyResponse)?;
        
        Ok(CompletionResponse::new(
            choice.message.content.clone(),
            response.usage.total_tokens,
        ))
    }
    
    /// Execute request with retry logic
    async fn execute_with_retry(
        &self,
        request: &OpenAIRequest,
    ) -> Result<OpenAIResponse, ProviderError> {
        let mut attempts = 0;
        let mut backoff_ms = 1000;
        
        loop {
            attempts += 1;
            
            match self.execute_request(request).await {
                Ok(response) => return Ok(response),
                Err(e) if attempts >= self.max_retries => return Err(e),
                Err(ProviderError::RateLimitExceeded) => {
                    // Exponential backoff
                    tokio::time::sleep(std::time::Duration::from_millis(backoff_ms)).await;
                    backoff_ms *= 2;
                },
                Err(e) => return Err(e),
            }
        }
    }
    
    async fn execute_request(
        &self,
        request: &OpenAIRequest,
    ) -> Result<OpenAIResponse, ProviderError> {
        let response = self.client
            .post(format!("{}/chat/completions", self.base_url))
            .bearer_auth(&self.api_key)
            .json(request)
            .send()
            .await
            .map_err(|e| ProviderError::NetworkError(e.to_string()))?;
        
        // Handle rate limiting
        if response.status() == 429 {
            return Err(ProviderError::RateLimitExceeded);
        }
        
        // Handle authentication errors
        if response.status() == 401 || response.status() == 403 {
            return Err(ProviderError::AuthenticationFailed);
        }
        
        // Handle server errors
        if response.status().is_server_error() {
            return Err(ProviderError::ServerError(response.status().as_u16()));
        }
        
        response.json::<OpenAIResponse>()
            .await
            .map_err(|e| ProviderError::DeserializationError(e.to_string()))
    }
}

#[async_trait]
impl AiProvider for OpenAIProvider {
    async fn complete(
        &self,
        request: CompletionRequest,
    ) -> Result<CompletionResponse, ProviderError> {
        let api_request = self.to_api_request(&request);
        let api_response = self.execute_with_retry(&api_request).await?;
        self.from_api_response(api_response)
    }
}

// OpenAI API types
#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    temperature: f32,
    max_tokens: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
    usage: OpenAIUsage,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    total_tokens: usize,
}
```

---

> **Navigation**: [Previous: Application Layer](spec-03-application-layer.md) | [Index](spec.md) | [Next: Testing Strategy](spec-05-testing-strategy.md) | [Appendix](spec-appendix.md)
