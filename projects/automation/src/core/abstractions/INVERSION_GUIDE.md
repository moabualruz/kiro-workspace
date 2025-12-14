# Dependency Inversion Implementation Guide

## Overview

This guide provides comprehensive documentation on the Dependency Inversion Principle (DIP) implementation in the workspace-tools codebase. It covers trait abstractions, dependency injection patterns, and practical examples for implementing and using the inversion system.

## Table of Contents

1. [Core Concepts](#core-concepts)
2. [Trait Abstractions](#trait-abstractions)
3. [Dependency Injection](#dependency-injection)
4. [Implementation Examples](#implementation-examples)
5. [Testing with Mocks](#testing-with-mocks)
6. [Migration Guide](#migration-guide)
7. [Best Practices](#best-practices)
8. [Troubleshooting](#troubleshooting)

## Core Concepts

### What is Dependency Inversion?

The Dependency Inversion Principle states:

> High-level modules should not depend on low-level modules. Both should depend on abstractions.
> Abstractions should not depend on details. Details should depend on abstractions.

### Why Use Dependency Inversion?

**Benefits**:

1. **Testability**: Mock implementations can replace real ones for testing
2. **Flexibility**: Implementations can be swapped without modifying high-level code
3. **Maintainability**: Clear separation of concerns reduces coupling
4. **Extensibility**: New implementations can be added without modifying existing code
5. **Reusability**: Abstractions can be used across multiple projects

### Dependency Flow

```
┌─────────────────────────────────────────┐
│     High-Level Business Logic           │
│  (commands, services, use cases)        │
└────────────────┬────────────────────────┘
                 │ depends on
                 ▼
┌─────────────────────────────────────────┐
│     Trait Abstractions (Contracts)      │
│  (CodeGenerator, StandardsValidator)    │
└────────────────┬────────────────────────┘
                 │ implemented by
                 ▼
┌─────────────────────────────────────────┐
│   Low-Level Implementations             │
│  (adapters, concrete types)             │
└─────────────────────────────────────────┘
```

## Trait Abstractions

### Available Abstractions

The codebase provides three core trait abstractions:

#### 1. CodeGenerator

**Purpose**: Abstraction for code generation operations

**Location**: `src/core/abstractions/code_generator.rs`

**Trait Definition**:

```rust
#[async_trait]
pub trait CodeGenerator: Send + Sync {
    async fn generate(
        &self,
        config: GenerationConfig,
        context: TemplateContext,
    ) -> CodeGeneratorResult<GenerationOutput>;

    async fn validate_config(&self, config: &GenerationConfig) -> CodeGeneratorResult<()>;

    async fn validate_context(&self, context: &TemplateContext) -> CodeGeneratorResult<()>;

    fn get_last_statistics(&self) -> Option<GenerationStatistics>;

    async fn reset(&self) -> CodeGeneratorResult<()>;
}
```

**Key Methods**:

- `generate()` - Execute the code generation pipeline
- `validate_config()` - Validate generation configuration
- `validate_context()` - Validate template context
- `get_last_statistics()` - Get statistics from last generation
- `reset()` - Reset generator state

**Error Type**: `CodeGeneratorError`

**Implementation**: `CodeGeneratorAdapter` wraps `GenerationOrchestrator`

#### 2. StandardsValidator

**Purpose**: Abstraction for standards validation operations

**Location**: `src/core/abstractions/standards_validator.rs`

**Trait Definition**:

```rust
#[async_trait]
pub trait StandardsValidator: Send + Sync {
    async fn validate_code(
        &self,
        code: &str,
        language: &str,
        file_path: &str,
    ) -> StandardsValidatorResult<ValidationResult>;

    async fn validate_against_standard(
        &self,
        code: &str,
        language: &str,
        standard_name: &str,
        file_path: &str,
    ) -> StandardsValidatorResult<ValidationResult>;

    async fn validate_rule(
        &self,
        code: &str,
        language: &str,
        rule_name: &str,
        file_path: &str,
    ) -> StandardsValidatorResult<ValidationResult>;

    async fn load_standards(&self, config_path: &str) -> StandardsValidatorResult<()>;

    fn get_standards(&self) -> StandardsValidatorResult<Vec<String>>;

    async fn reset(&self) -> StandardsValidatorResult<()>;
}
```

**Key Methods**:

- `validate_code()` - Validate code against all standards
- `validate_against_standard()` - Validate against specific standard
- `validate_rule()` - Validate against specific rule
- `load_standards()` - Load standards configuration
- `get_standards()` - Get all loaded standards
- `reset()` - Reset validator state

**Error Type**: `StandardsValidatorError`

**Implementation**: `StandardsValidatorAdapter` wraps standards validation logic

#### 3. StorageProvider

**Purpose**: Abstraction for storage operations

**Location**: `src/core/abstractions/storage_provider.rs`

**Trait Definition**:

```rust
#[async_trait]
pub trait StorageProvider: Send + Sync {
    async fn read(&self, path: &Path) -> StorageProviderResult<Vec<u8>>;

    async fn write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()>;

    async fn exists(&self, path: &Path) -> StorageProviderResult<bool>;

    async fn delete(&self, path: &Path) -> StorageProviderResult<()>;

    async fn list_dir(&self, path: &Path) -> StorageProviderResult<Vec<PathBuf>>;

    async fn create_dir(&self, path: &Path) -> StorageProviderResult<()>;

    async fn delete_dir(&self, path: &Path) -> StorageProviderResult<()>;

    async fn copy(&self, from: &Path, to: &Path) -> StorageProviderResult<()>;

    async fn metadata(&self, path: &Path) -> StorageProviderResult<Metadata>;

    async fn atomic_write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()>;

    async fn read_string(&self, path: &Path) -> StorageProviderResult<String>;

    async fn write_string(&self, path: &Path, content: &str) -> StorageProviderResult<()>;
}
```

**Key Methods**:

- `read()` - Read file contents as bytes
- `write()` - Write file contents
- `exists()` - Check if file exists
- `delete()` - Delete file
- `list_dir()` - List directory contents
- `create_dir()` - Create directory
- `delete_dir()` - Delete directory
- `copy()` - Copy file
- `metadata()` - Get file metadata
- `atomic_write()` - Atomic write operation
- `read_string()` - Read file as string
- `write_string()` - Write string to file

**Error Type**: `StorageProviderError`

**Implementation**: `StorageProviderAdapter` wraps file system operations

## Dependency Injection

### Injection Patterns

#### 1. Constructor Injection

The most common pattern - dependencies are provided through constructor parameters:

```rust
pub struct MyService {
    generator: Arc<dyn CodeGenerator>,
    validator: Arc<dyn StandardsValidator>,
    storage: Arc<dyn StorageProvider>,
}

impl MyService {
    pub fn new(
        generator: Arc<dyn CodeGenerator>,
        validator: Arc<dyn StandardsValidator>,
        storage: Arc<dyn StorageProvider>,
    ) -> Self {
        Self {
            generator,
            validator,
            storage,
        }
    }

    pub async fn process(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Use injected dependencies
        self.generator.validate_config(&config).await?;
        self.validator.validate_code(&code, "rust", "main.rs").await?;
        self.storage.write_string(Path::new("output.txt"), "result").await?;
        Ok(())
    }
}
```

#### 2. Factory Pattern

For complex initialization or multiple implementations:

```rust
pub trait ServiceFactory {
    fn create_code_generator(&self) -> Arc<dyn CodeGenerator>;
    fn create_standards_validator(&self) -> Arc<dyn StandardsValidator>;
    fn create_storage_provider(&self) -> Arc<dyn StorageProvider>;
}

pub struct DefaultServiceFactory;

impl ServiceFactory for DefaultServiceFactory {
    fn create_code_generator(&self) -> Arc<dyn CodeGenerator> {
        Arc::new(CodeGeneratorAdapter::new(GenerationOrchestrator::new()))
    }

    fn create_standards_validator(&self) -> Arc<dyn StandardsValidator> {
        Arc::new(StandardsValidatorAdapter::new())
    }

    fn create_storage_provider(&self) -> Arc<dyn StorageProvider> {
        Arc::new(StorageProviderAdapter::new())
    }
}

// Usage
let factory = DefaultServiceFactory;
let generator = factory.create_code_generator();
let validator = factory.create_standards_validator();
let storage = factory.create_storage_provider();
let service = MyService::new(generator, validator, storage);
```

#### 3. Builder Pattern

For optional dependencies or complex configuration:

```rust
pub struct ServiceBuilder {
    generator: Option<Arc<dyn CodeGenerator>>,
    validator: Option<Arc<dyn StandardsValidator>>,
    storage: Option<Arc<dyn StorageProvider>>,
}

impl ServiceBuilder {
    pub fn new() -> Self {
        Self {
            generator: None,
            validator: None,
            storage: None,
        }
    }

    pub fn with_generator(mut self, generator: Arc<dyn CodeGenerator>) -> Self {
        self.generator = Some(generator);
        self
    }

    pub fn with_validator(mut self, validator: Arc<dyn StandardsValidator>) -> Self {
        self.validator = Some(validator);
        self
    }

    pub fn with_storage(mut self, storage: Arc<dyn StorageProvider>) -> Self {
        self.storage = Some(storage);
        self
    }

    pub fn build(self) -> Result<MyService, String> {
        let generator = self.generator.ok_or("Generator not provided")?;
        let validator = self.validator.ok_or("Validator not provided")?;
        let storage = self.storage.ok_or("Storage not provided")?;
        Ok(MyService::new(generator, validator, storage))
    }
}

// Usage
let service = ServiceBuilder::new()
    .with_generator(Arc::new(CodeGeneratorAdapter::new(GenerationOrchestrator::new())))
    .with_validator(Arc::new(StandardsValidatorAdapter::new()))
    .with_storage(Arc::new(StorageProviderAdapter::new()))
    .build()?;
```

#### 4. Service Container Pattern

For managing multiple services and their dependencies:

```rust
pub struct ServiceContainer {
    generator: Arc<dyn CodeGenerator>,
    validator: Arc<dyn StandardsValidator>,
    storage: Arc<dyn StorageProvider>,
}

impl ServiceContainer {
    pub fn new(
        generator: Arc<dyn CodeGenerator>,
        validator: Arc<dyn StandardsValidator>,
        storage: Arc<dyn StorageProvider>,
    ) -> Self {
        Self {
            generator,
            validator,
            storage,
        }
    }

    pub fn get_generator(&self) -> Arc<dyn CodeGenerator> {
        Arc::clone(&self.generator)
    }

    pub fn get_validator(&self) -> Arc<dyn StandardsValidator> {
        Arc::clone(&self.validator)
    }

    pub fn get_storage(&self) -> Arc<dyn StorageProvider> {
        Arc::clone(&self.storage)
    }
}

// Usage
let container = ServiceContainer::new(
    Arc::new(CodeGeneratorAdapter::new(GenerationOrchestrator::new())),
    Arc::new(StandardsValidatorAdapter::new()),
    Arc::new(StorageProviderAdapter::new()),
);

let generator = container.get_generator();
let validator = container.get_validator();
let storage = container.get_storage();
```

## Implementation Examples

### Example 1: Using CodeGenerator

```rust
use crate::core::abstractions::CodeGenerator;
use std::sync::Arc;

pub async fn generate_project(
    generator: Arc<dyn CodeGenerator>,
    config: GenerationConfig,
    context: TemplateContext,
) -> Result<(), Box<dyn std::error::Error>> {
    // Validate inputs
    generator.validate_config(&config).await?;
    generator.validate_context(&context).await?;

    // Generate code
    let output = generator.generate(config, context).await?;

    // Check results
    println!("Generated {} files", output.files.len());
    println!("Statistics: {:?}", output.statistics);

    // Get statistics
    if let Some(stats) = generator.get_last_statistics() {
        println!("Total lines: {}", stats.total_lines);
        println!("Duration: {}ms", stats.duration_ms);
    }

    Ok(())
}
```

### Example 2: Using StandardsValidator

```rust
use crate::core::abstractions::StandardsValidator;
use std::sync::Arc;

pub async fn validate_code(
    validator: Arc<dyn StandardsValidator>,
    code: &str,
    language: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Load standards
    validator.load_standards("config/standards.yaml").await?;

    // Get available standards
    let standards = validator.get_standards()?;
    println!("Available standards: {:?}", standards);

    // Validate code
    let result = validator.validate_code(code, language, "src/main.rs").await?;

    // Check results
    if !result.passed {
        println!("Found {} violations", result.total_violations);
        for violation in &result.violations {
            println!("  - {}: {}", violation.rule_name, violation.message);
        }
    } else {
        println!("Code validation passed!");
    }

    Ok(())
}
```

### Example 3: Using StorageProvider

```rust
use crate::core::abstractions::StorageProvider;
use std::sync::Arc;
use std::path::Path;

pub async fn save_and_verify(
    storage: Arc<dyn StorageProvider>,
    path: &str,
    content: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(path);

    // Write file
    storage.write_string(path, content).await?;

    // Verify file exists
    let exists = storage.exists(path).await?;
    println!("File exists: {}", exists);

    // Get metadata
    let metadata = storage.metadata(path).await?;
    println!("File size: {} bytes", metadata.len());

    // Read file back
    let read_content = storage.read_string(path).await?;
    assert_eq!(content, read_content);

    Ok(())
}
```

### Example 4: Combining Multiple Abstractions

```rust
use crate::core::abstractions::{CodeGenerator, StandardsValidator, StorageProvider};
use std::sync::Arc;
use std::path::Path;

pub struct CodeGenerationPipeline {
    generator: Arc<dyn CodeGenerator>,
    validator: Arc<dyn StandardsValidator>,
    storage: Arc<dyn StorageProvider>,
}

impl CodeGenerationPipeline {
    pub fn new(
        generator: Arc<dyn CodeGenerator>,
        validator: Arc<dyn StandardsValidator>,
        storage: Arc<dyn StorageProvider>,
    ) -> Self {
        Self {
            generator,
            validator,
            storage,
        }
    }

    pub async fn execute(
        &self,
        config: GenerationConfig,
        context: TemplateContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Step 1: Generate code
        println!("Generating code...");
        let output = self.generator.generate(config, context).await?;
        println!("Generated {} files", output.files.len());

        // Step 2: Validate generated code
        println!("Validating generated code...");
        for file in &output.files {
            let content = self.storage.read_string(Path::new(&file.path)).await?;
            let result = self.validator.validate_code(&content, "rust", &file.path).await?;
            if !result.passed {
                println!("Validation failed for {}: {} violations", file.path, result.total_violations);
            }
        }

        // Step 3: Save results
        println!("Saving results...");
        let stats_json = serde_json::to_string(&output.statistics)?;
        self.storage.write_string(Path::new("generation_stats.json"), &stats_json).await?;

        println!("Pipeline completed successfully!");
        Ok(())
    }
}
```

## Testing with Mocks

### Creating Mock Implementations

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::sync::Arc;

    // Mock CodeGenerator
    struct MockCodeGenerator {
        should_fail: bool,
    }

    #[async_trait]
    impl CodeGenerator for MockCodeGenerator {
        async fn generate(
            &self,
            _config: GenerationConfig,
            _context: TemplateContext,
        ) -> CodeGeneratorResult<GenerationOutput> {
            if self.should_fail {
                Err(CodeGeneratorError::generation_failed("Mock error"))
            } else {
                Ok(GenerationOutput {
                    files: vec![],
                    metadata_updates: HashMap::new(),
                    validation_results: ValidationResults {
                        passed: true,
                        errors: vec![],
                        warnings: vec![],
                        total_files: 0,
                        files_with_errors: 0,
                        files_with_warnings: 0,
                    },
                    statistics: GenerationStatistics {
                        total_files: 0,
                        total_lines: 0,
                        templates_applied: 0,
                        boilerplates_applied: 0,
                        duration_ms: 0,
                        conflicts_resolved: 0,
                    },
                })
            }
        }

        async fn validate_config(&self, _config: &GenerationConfig) -> CodeGeneratorResult<()> {
            Ok(())
        }

        async fn validate_context(&self, _context: &TemplateContext) -> CodeGeneratorResult<()> {
            Ok(())
        }

        fn get_last_statistics(&self) -> Option<GenerationStatistics> {
            None
        }

        async fn reset(&self) -> CodeGeneratorResult<()> {
            Ok(())
        }
    }

    // Mock StandardsValidator
    struct MockStandardsValidator;

    #[async_trait]
    impl StandardsValidator for MockStandardsValidator {
        async fn validate_code(
            &self,
            _code: &str,
            _language: &str,
            _file_path: &str,
        ) -> StandardsValidatorResult<ValidationResult> {
            Ok(ValidationResult {
                passed: true,
                violations: vec![],
                total_violations: 0,
            })
        }

        async fn validate_against_standard(
            &self,
            _code: &str,
            _language: &str,
            _standard_name: &str,
            _file_path: &str,
        ) -> StandardsValidatorResult<ValidationResult> {
            Ok(ValidationResult {
                passed: true,
                violations: vec![],
                total_violations: 0,
            })
        }

        async fn validate_rule(
            &self,
            _code: &str,
            _language: &str,
            _rule_name: &str,
            _file_path: &str,
        ) -> StandardsValidatorResult<ValidationResult> {
            Ok(ValidationResult {
                passed: true,
                violations: vec![],
                total_violations: 0,
            })
        }

        async fn load_standards(&self, _config_path: &str) -> StandardsValidatorResult<()> {
            Ok(())
        }

        fn get_standards(&self) -> StandardsValidatorResult<Vec<String>> {
            Ok(vec!["rust".to_string(), "typescript".to_string()])
        }

        async fn reset(&self) -> StandardsValidatorResult<()> {
            Ok(())
        }
    }

    // Mock StorageProvider
    struct MockStorageProvider {
        files: Arc<Mutex<HashMap<PathBuf, Vec<u8>>>>,
    }

    #[async_trait]
    impl StorageProvider for MockStorageProvider {
        async fn read(&self, path: &Path) -> StorageProviderResult<Vec<u8>> {
            let files = self.files.lock().await;
            files
                .get(path)
                .cloned()
                .ok_or_else(|| StorageProviderError::not_found(path))
        }

        async fn write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()> {
            let mut files = self.files.lock().await;
            files.insert(path.to_path_buf(), content.to_vec());
            Ok(())
        }

        async fn exists(&self, path: &Path) -> StorageProviderResult<bool> {
            let files = self.files.lock().await;
            Ok(files.contains_key(path))
        }

        async fn delete(&self, path: &Path) -> StorageProviderResult<()> {
            let mut files = self.files.lock().await;
            files.remove(path);
            Ok(())
        }

        async fn list_dir(&self, _path: &Path) -> StorageProviderResult<Vec<PathBuf>> {
            Ok(vec![])
        }

        async fn create_dir(&self, _path: &Path) -> StorageProviderResult<()> {
            Ok(())
        }

        async fn delete_dir(&self, _path: &Path) -> StorageProviderResult<()> {
            Ok(())
        }

        async fn copy(&self, from: &Path, to: &Path) -> StorageProviderResult<()> {
            let files = self.files.lock().await;
            if let Some(content) = files.get(from) {
                drop(files);
                self.write(to, content).await?;
            }
            Ok(())
        }

        async fn metadata(&self, path: &Path) -> StorageProviderResult<Metadata> {
            let files = self.files.lock().await;
            if let Some(content) = files.get(path) {
                Ok(Metadata {
                    len: content.len() as u64,
                    is_dir: false,
                })
            } else {
                Err(StorageProviderError::not_found(path))
            }
        }

        async fn atomic_write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()> {
            self.write(path, content).await
        }

        async fn read_string(&self, path: &Path) -> StorageProviderResult<String> {
            let content = self.read(path).await?;
            String::from_utf8(content)
                .map_err(|_| StorageProviderError::invalid_utf8(path))
        }

        async fn write_string(&self, path: &Path, content: &str) -> StorageProviderResult<()> {
            self.write(path, content.as_bytes()).await
        }
    }

    #[tokio::test]
    async fn test_with_mocks() {
        let generator = Arc::new(MockCodeGenerator { should_fail: false });
        let validator = Arc::new(MockStandardsValidator);
        let storage = Arc::new(MockStorageProvider {
            files: Arc::new(Mutex::new(HashMap::new())),
        });

        let pipeline = CodeGenerationPipeline::new(generator, validator, storage);
        let config = GenerationConfig::default();
        let context = TemplateContext::new();

        let result = pipeline.execute(config, context).await;
        assert!(result.is_ok());
    }
}
```

## Migration Guide

### Step 1: Identify Dependencies

Find all places where concrete types are directly instantiated:

```rust
// Before: Direct instantiation
let generator = GenerationOrchestrator::new();
let validator = StandardsValidator::new();
let storage = FileSystemStorage::new();
```

### Step 2: Create Adapters

Wrap concrete types with adapter implementations:

```rust
// After: Using adapters
let generator = Arc::new(CodeGeneratorAdapter::new(GenerationOrchestrator::new()));
let validator = Arc::new(StandardsValidatorAdapter::new());
let storage = Arc::new(StorageProviderAdapter::new());
```

### Step 3: Update Constructors

Accept trait objects instead of concrete types:

```rust
// Before: Concrete types
pub struct MyService {
    generator: GenerationOrchestrator,
    validator: StandardsValidator,
}

impl MyService {
    pub fn new() -> Self {
        Self {
            generator: GenerationOrchestrator::new(),
            validator: StandardsValidator::new(),
        }
    }
}

// After: Trait objects
pub struct MyService {
    generator: Arc<dyn CodeGenerator>,
    validator: Arc<dyn StandardsValidator>,
}

impl MyService {
    pub fn new(
        generator: Arc<dyn CodeGenerator>,
        validator: Arc<dyn StandardsValidator>,
    ) -> Self {
        Self { generator, validator }
    }
}
```

### Step 4: Update Tests

Create mock implementations for testing:

```rust
// Before: Testing with real implementations
#[test]
fn test_my_service() {
    let service = MyService::new();
    // Test logic
}

// After: Testing with mocks
#[tokio::test]
async fn test_my_service() {
    let generator = Arc::new(MockCodeGenerator { should_fail: false });
    let validator = Arc::new(MockStandardsValidator);
    let service = MyService::new(generator, validator);
    // Test logic
}
```

### Step 5: Verify Compilation

Ensure all code compiles without errors:

```bash
cargo build
cargo check
```

### Step 6: Run Tests

Verify all tests pass with new abstractions:

```bash
cargo test --all
```

## Best Practices

### 1. Use Arc for Trait Objects

Always wrap trait objects in `Arc` for shared ownership:

```rust
// Good
let generator: Arc<dyn CodeGenerator> = Arc::new(CodeGeneratorAdapter::new(...));

// Avoid
let generator: Box<dyn CodeGenerator> = Box::new(CodeGeneratorAdapter::new(...));
```

### 2. Validate Inputs

Always validate inputs in trait methods:

```rust
#[async_trait]
impl CodeGenerator for CodeGeneratorAdapter {
    async fn generate(
        &self,
        config: GenerationConfig,
        context: TemplateContext,
    ) -> CodeGeneratorResult<GenerationOutput> {
        // Validate inputs
        if config.output_dir.is_empty() {
            return Err(CodeGeneratorError::validation_failed("Output directory is required"));
        }
        // Process
    }
}
```

### 3. Document Error Conditions

Clearly document what errors can occur:

```rust
/// Generates code based on configuration and context.
///
/// # Errors
///
/// Returns `CodeGeneratorError::validation_failed` if configuration is invalid.
/// Returns `CodeGeneratorError::generation_failed` if generation fails.
async fn generate(
    &self,
    config: GenerationConfig,
    context: TemplateContext,
) -> CodeGeneratorResult<GenerationOutput>;
```

### 4. Keep Traits Focused

Each trait should have a single responsibility:

```rust
// Good: Single responsibility
pub trait CodeGenerator {
    async fn generate(...) -> CodeGeneratorResult<GenerationOutput>;
}

// Avoid: Multiple responsibilities
pub trait CodeGeneratorAndValidator {
    async fn generate(...) -> Result<GenerationOutput>;
    async fn validate(...) -> Result<ValidationResult>;
}
```

### 5. Test with Mocks

Always create mock implementations for testing:

```rust
#[cfg(test)]
mod tests {
    struct MockCodeGenerator;

    #[async_trait]
    impl CodeGenerator for MockCodeGenerator {
        // Mock implementation
    }
}
```

### 6. Use Dependency Injection

Inject dependencies rather than creating them internally:

```rust
// Good: Dependencies injected
pub fn new(
    generator: Arc<dyn CodeGenerator>,
    validator: Arc<dyn StandardsValidator>,
) -> Self { ... }

// Avoid: Creating dependencies internally
pub fn new() -> Self {
    let generator = Arc::new(CodeGeneratorAdapter::new(...));
    let validator = Arc::new(StandardsValidatorAdapter::new(...));
    ...
}
```

## Troubleshooting

### Issue: "trait object cannot be sent between threads safely"

**Cause**: Trait object doesn't implement `Send + Sync`

**Solution**: Ensure trait definition includes `Send + Sync`:

```rust
pub trait CodeGenerator: Send + Sync {
    // ...
}
```

### Issue: "cannot move out of trait object"

**Cause**: Trying to move value out of trait object

**Solution**: Use references or clone values:

```rust
// Avoid
let value = trait_obj.get_value();  // Can't move

// Good
let value = trait_obj.get_value_ref();  // Use reference
let value = trait_obj.get_value().clone();  // Clone if needed
```

### Issue: "type mismatch: expected trait object, found struct"

**Cause**: Passing concrete type where trait object is expected

**Solution**: Wrap in adapter and Arc:

```rust
// Avoid
let generator: Arc<dyn CodeGenerator> = Arc::new(GenerationOrchestrator::new());

// Good
let generator: Arc<dyn CodeGenerator> = Arc::new(CodeGeneratorAdapter::new(GenerationOrchestrator::new()));
```

### Issue: "mock implementation doesn't match trait"

**Cause**: Mock doesn't implement all trait methods

**Solution**: Implement all required methods:

```rust
#[async_trait]
impl CodeGenerator for MockCodeGenerator {
    async fn generate(...) -> CodeGeneratorResult<GenerationOutput> { ... }
    async fn validate_config(...) -> CodeGeneratorResult<()> { ... }
    async fn validate_context(...) -> CodeGeneratorResult<()> { ... }
    fn get_last_statistics(...) -> Option<GenerationStatistics> { ... }
    async fn reset(...) -> CodeGeneratorResult<()> { ... }
}
```

## See Also

- [Dependency Inversion Principle](https://en.wikipedia.org/wiki/Dependency_inversion_principle)
- [Trait Objects in Rust](https://doc.rust-lang.org/book/ch17-02-using-trait-objects.html)
- [Async Traits](https://docs.rs/async-trait/latest/async_trait/)
- [Dependency Injection Patterns](https://en.wikipedia.org/wiki/Dependency_injection)
- [DESIGN.md](./DESIGN.md) - Core abstractions design guide

