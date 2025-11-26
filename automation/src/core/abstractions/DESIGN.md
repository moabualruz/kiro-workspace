# Core Abstractions Design Guide

## Overview

The core abstractions module provides trait-based abstractions for critical infrastructure services. This design enables dependency inversion, allowing high-level modules to depend on abstractions rather than concrete implementations.

## Architecture

### Dependency Inversion Principle

The abstractions follow the Dependency Inversion Principle (DIP):

```
High-Level Modules
        ↓
   Abstractions (Traits)
        ↑
Low-Level Modules
```

- High-level modules depend on abstractions
- Low-level modules implement abstractions
- Both depend on abstractions, not on each other

### Benefits

1. **Testability**: Easy to create mock implementations for testing
2. **Flexibility**: Implementations can be swapped without modifying high-level code
3. **Maintainability**: Clear separation of concerns and reduced coupling
4. **Extensibility**: New implementations can be added without modifying existing code

## Traits

### CodeGenerator

**Purpose**: Abstraction for code generation operations

**Location**: `src/core/abstractions/code_generator.rs`

**Key Methods**:

- `generate()` - Execute the code generation pipeline
- `validate_config()` - Validate generation configuration
- `validate_context()` - Validate template context
- `get_last_statistics()` - Get statistics from last generation
- `reset()` - Reset generator state

**Implementation**: `CodeGeneratorAdapter` wraps `GenerationOrchestrator`

**Example Usage**:

```rust
use crate::core::abstractions::CodeGenerator;
use std::sync::Arc;

async fn generate_project(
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
    
    Ok(())
}
```

### StandardsValidator

**Purpose**: Abstraction for standards validation operations

**Location**: `src/core/abstractions/standards_validator.rs`

**Key Methods**:

- `validate_code()` - Validate code against all standards
- `validate_against_standard()` - Validate against specific standard
- `validate_rule()` - Validate against specific rule
- `load_standards()` - Load standards configuration
- `get_standards()` - Get all loaded standards
- `reset()` - Reset validator state

**Example Usage**:

```rust
use crate::core::abstractions::StandardsValidator;
use std::sync::Arc;

async fn validate_code(
    validator: Arc<dyn StandardsValidator>,
    code: &str,
    language: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Load standards
    validator.load_standards("config/standards.yaml").await?;
    
    // Validate code
    let result = validator.validate_code(code, language, "src/main.rs").await?;
    
    // Check results
    if !result.passed {
        println!("Found {} violations", result.total_violations);
        for violation in &result.violations {
            println!("  - {}: {}", violation.rule_name, violation.message);
        }
    }
    
    Ok(())
}
```

### StorageProvider

**Purpose**: Abstraction for storage operations

**Location**: `src/core/abstractions/storage_provider.rs`

**Key Methods**:

- `read()` - Read file contents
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

**Example Usage**:

```rust
use crate::core::abstractions::StorageProvider;
use std::sync::Arc;
use std::path::Path;

async fn save_file(
    storage: Arc<dyn StorageProvider>,
    path: &str,
    content: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Write file
    storage.write_string(Path::new(path), content).await?;
    
    // Verify file exists
    let exists = storage.exists(Path::new(path)).await?;
    println!("File exists: {}", exists);
    
    // Read file back
    let read_content = storage.read_string(Path::new(path)).await?;
    assert_eq!(content, read_content);
    
    Ok(())
}
```

## Error Handling

Each trait has its own error type:

- `CodeGeneratorError` - Errors from code generation
- `StandardsValidatorError` - Errors from standards validation
- `StorageProviderError` - Errors from storage operations

All error types implement:

- `std::error::Error` trait
- `Display` trait for user-friendly messages
- `Clone` for error propagation
- `Serialize`/`Deserialize` for serialization

**Example**:

```rust
use crate::core::abstractions::CodeGeneratorError;

let error = CodeGeneratorError::validation_failed("Invalid configuration");
println!("Error: {}", error);  // Prints: [VALIDATION_FAILED] Invalid configuration
```

## Implementing New Traits

To implement a new trait abstraction:

1. **Define the trait** in a new module under `src/core/abstractions/`
2. **Document all methods** with clear contracts and error handling
3. **Include examples** of trait usage
4. **Create an adapter** that wraps the concrete implementation
5. **Add re-exports** in `mod.rs` for public API
6. **Update documentation** with implementation examples

### Example: Implementing a New Trait

```rust
// 1. Define the trait
#[async_trait]
pub trait MyService: Send + Sync {
    async fn do_something(&self, input: &str) -> MyServiceResult<String>;
}

// 2. Create an adapter
pub struct MyServiceAdapter {
    inner: Mutex<ConcreteImplementation>,
}

impl MyServiceAdapter {
    pub fn new(inner: ConcreteImplementation) -> Self {
        Self {
            inner: Mutex::new(inner),
        }
    }
}

// 3. Implement the trait
#[async_trait]
impl MyService for MyServiceAdapter {
    async fn do_something(&self, input: &str) -> MyServiceResult<String> {
        let mut inner = self.inner.lock().await;
        inner.do_something(input).await
    }
}

// 4. Add re-export in mod.rs
pub use my_service::{MyService, MyServiceAdapter, MyServiceError};
```

## Testing with Mocks

The abstractions enable easy testing with mock implementations:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    struct MockCodeGenerator;

    #[async_trait]
    impl CodeGenerator for MockCodeGenerator {
        async fn generate(
            &self,
            _config: GenerationConfig,
            _context: TemplateContext,
        ) -> CodeGeneratorResult<GenerationOutput> {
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

    #[tokio::test]
    async fn test_with_mock() {
        let generator = Arc::new(MockCodeGenerator);
        let config = GenerationConfig::default();
        let context = TemplateContext::new();
        
        let result = generator.generate(config, context).await;
        assert!(result.is_ok());
    }
}
```

## Dependency Injection Patterns

### Constructor Injection

```rust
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

### Factory Pattern

```rust
pub trait ServiceFactory {
    fn create_code_generator(&self) -> Arc<dyn CodeGenerator>;
    fn create_standards_validator(&self) -> Arc<dyn StandardsValidator>;
}

pub struct DefaultServiceFactory;

impl ServiceFactory for DefaultServiceFactory {
    fn create_code_generator(&self) -> Arc<dyn CodeGenerator> {
        Arc::new(CodeGeneratorAdapter::new(GenerationOrchestrator::new(
            // ... dependencies
        )))
    }

    fn create_standards_validator(&self) -> Arc<dyn StandardsValidator> {
        // ... create validator
    }
}
```

### Builder Pattern

```rust
pub struct ServiceBuilder {
    generator: Option<Arc<dyn CodeGenerator>>,
    validator: Option<Arc<dyn StandardsValidator>>,
}

impl ServiceBuilder {
    pub fn new() -> Self {
        Self {
            generator: None,
            validator: None,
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

    pub fn build(self) -> Result<MyService, String> {
        let generator = self.generator.ok_or("Generator not provided")?;
        let validator = self.validator.ok_or("Validator not provided")?;
        Ok(MyService::new(generator, validator))
    }
}
```

## Best Practices

1. **Always use trait objects** (`Arc<dyn Trait>`) for dependency injection
2. **Validate inputs** in trait methods before processing
3. **Document error conditions** clearly in trait documentation
4. **Provide sensible defaults** in error types
5. **Use async/await** for I/O-bound operations
6. **Keep traits focused** - each trait should have a single responsibility
7. **Test with mocks** - create mock implementations for all traits
8. **Version traits carefully** - adding methods breaks existing implementations

## Migration Guide

To migrate existing code to use abstractions:

1. **Identify dependencies** - Find all places where concrete types are used
2. **Create adapters** - Wrap concrete types with adapter implementations
3. **Update constructors** - Accept trait objects instead of concrete types
4. **Update tests** - Create mock implementations for testing
5. **Verify compilation** - Ensure all code compiles without errors
6. **Run tests** - Verify all tests pass with new abstractions

## See Also

- [Dependency Inversion Principle](https://en.wikipedia.org/wiki/Dependency_inversion_principle)
- [Trait Objects in Rust](https://doc.rust-lang.org/book/ch17-02-using-trait-objects.html)
- [Async Traits](https://docs.rs/async-trait/latest/async_trait/)
- [Dependency Injection Patterns](https://en.wikipedia.org/wiki/Dependency_injection)
