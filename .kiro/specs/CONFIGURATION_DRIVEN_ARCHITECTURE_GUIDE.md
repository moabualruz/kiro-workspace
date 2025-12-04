# Configuration-Driven Architecture Guide

**Purpose**: Quick reference for implementing language-agnostic, configuration-driven features in ricecoder

**Applies To**: ricecoder-lsp, ricecoder-completion, ricecoder-refactoring, and future ricecoder features

---

## Core Principles

### 1. Generic First
- Implement generic, language-agnostic functionality first
- Language-specific behavior is added through configuration, not hardcoding
- System works for any language, even without configuration

### 2. Configuration-Driven
- All language-specific behavior is defined in configuration files (YAML/JSON)
- Configuration is loaded at runtime, not compiled into code
- Configuration can be changed without restarting the server

### 3. Pluggable Providers
- Language-specific logic is provided through trait implementations
- Providers are registered in configuration
- Multiple providers can coexist for different languages

### 4. Graceful Degradation
- System provides generic functionality for unconfigured languages
- Unconfigured languages don't break the system
- Configuration is optional; system works without it

---

## Architecture Pattern

```
┌─────────────────────────────────────────────────────────────┐
│         Configuration Loader                                 │
│  - Load language definitions from files                      │
│  - Validate configuration                                    │
│  - Register providers                                        │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│    Generic Engine (Language-Agnostic)                        │
│  - Accepts language: &str parameter (not Language enum)      │
│  - Queries provider registry for language-specific behavior  │
│  - Falls back to generic implementation if no provider       │
│  - Supports hot-reload of providers                          │
└─────────────────────────────────────────────────────────────┘
```

---

## Implementation Checklist

### 1. Define Core Traits

```rust
// Generic trait that works for any language
pub trait MyEngine {
    async fn process(&self, code: &str, language: &str) -> Result<Output>;
}

// Pluggable provider for language-specific behavior
pub trait MyProvider: Send + Sync {
    fn language(&self) -> &str;
    async fn process(&self, code: &str) -> Result<Output>;
}
```

**Key Points**:
- Use `language: &str` instead of `Language` enum
- Providers implement language-specific logic
- Generic engine delegates to providers when available

### 2. Create Configuration Structures

```rust
pub struct LanguageConfig {
    pub language: String,
    pub file_extensions: Vec<String>,
    pub provider: Option<String>,  // Reference to provider
    pub rules: Vec<Rule>,          // Language-specific rules
    pub settings: serde_json::Value,  // Custom settings
}

pub struct Rule {
    pub name: String,
    pub pattern: String,
    pub action: String,
}
```

**Key Points**:
- Configuration is serializable (serde)
- Support custom settings as JSON
- Rules are defined in configuration, not code

### 3. Implement Configuration Loader

```rust
pub struct ConfigLoader {
    providers: HashMap<String, Arc<dyn MyProvider>>,
    configs: HashMap<String, LanguageConfig>,
}

impl ConfigLoader {
    pub fn load_from_file(path: &Path) -> Result<Self> {
        // Load YAML/JSON configuration
        // Validate configuration
        // Register providers
        // Return loader
    }
    
    pub fn get_provider(&self, language: &str) -> Option<Arc<dyn MyProvider>> {
        self.providers.get(language).cloned()
    }
    
    pub fn reload(&mut self, path: &Path) -> Result<()> {
        // Hot-reload configuration without restart
    }
}
```

**Key Points**:
- Load configuration from files
- Validate configuration
- Support hot-reload
- Provide provider lookup by language

### 4. Implement Generic Engine

```rust
pub struct MyEngine {
    config_loader: Arc<ConfigLoader>,
}

impl MyEngine {
    pub async fn process(&self, code: &str, language: &str) -> Result<Output> {
        // Try to get language-specific provider
        if let Some(provider) = self.config_loader.get_provider(language) {
            return provider.process(code).await;
        }
        
        // Fall back to generic implementation
        self.process_generic(code).await
    }
    
    async fn process_generic(&self, code: &str) -> Result<Output> {
        // Generic, language-agnostic implementation
        // Works for any language
    }
}
```

**Key Points**:
- Query provider registry first
- Fall back to generic implementation
- Generic implementation works for any language

### 5. Create Configuration Files

```yaml
# config/languages/rust.yaml
language: rust
file_extensions:
  - .rs
  - .toml

provider: tree-sitter-rust

rules:
  - name: unused_variable
    pattern: "let \\w+ ="
    action: warn

settings:
  indent_size: 4
  max_line_length: 100
```

**Key Points**:
- One configuration file per language
- Reference providers by name
- Define rules in configuration
- Support custom settings

### 6. Write Tests

```rust
#[test]
fn test_generic_fallback() {
    // Test that generic implementation works for unconfigured language
    let engine = MyEngine::new();
    let result = engine.process("code", "unknown-language");
    assert!(result.is_ok());
}

#[test]
fn test_provider_override() {
    // Test that provider is used when available
    let engine = MyEngine::with_config("config/languages/rust.yaml");
    let result = engine.process("code", "rust");
    assert!(result.is_ok());
}

#[test]
fn test_hot_reload() {
    // Test that configuration can be reloaded
    let mut engine = MyEngine::with_config("config/languages/rust.yaml");
    engine.reload("config/languages/rust.yaml");
    // Verify new configuration is loaded
}
```

**Key Points**:
- Test generic fallback
- Test provider override
- Test hot-reload
- Test configuration validation

---

## Configuration File Format

### YAML Format (Recommended)

```yaml
language: rust
file_extensions:
  - .rs
  - .toml

# Provider reference
provider: tree-sitter-rust

# Rules (language-specific)
rules:
  - name: rule_name
    pattern: "regex_pattern"
    severity: error|warning|info
    message: "Human-readable message"
    fix_template: "Code template for fix"

# Custom settings
settings:
  key1: value1
  key2: value2
```

### JSON Format (Alternative)

```json
{
  "language": "rust",
  "file_extensions": [".rs", ".toml"],
  "provider": "tree-sitter-rust",
  "rules": [
    {
      "name": "rule_name",
      "pattern": "regex_pattern",
      "severity": "error",
      "message": "Human-readable message"
    }
  ],
  "settings": {
    "key1": "value1"
  }
}
```

---

## Common Patterns

### Pattern 1: Rule-Based Processing

```rust
pub struct RuleEngine {
    rules: Vec<Rule>,
}

impl RuleEngine {
    pub fn apply(&self, code: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        for rule in &self.rules {
            if let Ok(regex) = Regex::new(&rule.pattern) {
                for m in regex.find_iter(code) {
                    findings.push(Finding {
                        rule: rule.name.clone(),
                        range: (m.start(), m.end()),
                        message: rule.message.clone(),
                    });
                }
            }
        }
        findings
    }
}
```

**Use Case**: Diagnostics, linting, pattern matching

### Pattern 2: Template-Based Transformation

```rust
pub struct TransformationEngine {
    transformations: Vec<Transformation>,
}

impl TransformationEngine {
    pub fn apply(&self, code: &str, transformation: &str) -> Result<String> {
        let t = self.transformations.iter()
            .find(|t| t.name == transformation)
            .ok_or("Transformation not found")?;
        
        let regex = Regex::new(&t.from_pattern)?;
        Ok(regex.replace_all(code, &t.to_pattern).to_string())
    }
}
```

**Use Case**: Code actions, refactoring, transformations

### Pattern 3: Provider Registry

```rust
pub struct ProviderRegistry {
    providers: HashMap<String, Arc<dyn MyProvider>>,
}

impl ProviderRegistry {
    pub fn register(&mut self, language: &str, provider: Arc<dyn MyProvider>) {
        self.providers.insert(language.to_string(), provider);
    }
    
    pub fn get(&self, language: &str) -> Option<Arc<dyn MyProvider>> {
        self.providers.get(language).cloned()
    }
    
    pub fn languages(&self) -> Vec<&str> {
        self.providers.keys().map(|s| s.as_str()).collect()
    }
}
```

**Use Case**: Managing multiple language providers

---

## Best Practices

### DO

✅ Use `language: &str` instead of `Language` enum
✅ Load configuration from files
✅ Support hot-reload
✅ Provide generic fallback
✅ Validate configuration
✅ Use trait objects for providers
✅ Document configuration format
✅ Test generic and provider paths

### DON'T

❌ Hardcode language-specific logic
❌ Use `Language` enum (too restrictive)
❌ Require configuration (make it optional)
❌ Ignore configuration errors
❌ Restart server to reload configuration
❌ Use string matching for language detection
❌ Assume specific language support

---

## Migration Guide

### From Hardcoded to Configuration-Driven

**Before** (Hardcoded):
```rust
pub fn analyze(&self, code: &str, language: Language) -> Result<Output> {
    match language {
        Language::Rust => self.analyze_rust(code),
        Language::TypeScript => self.analyze_typescript(code),
        Language::Python => self.analyze_python(code),
    }
}
```

**After** (Configuration-Driven):
```rust
pub fn analyze(&self, code: &str, language: &str) -> Result<Output> {
    if let Some(provider) = self.config_loader.get_provider(language) {
        return provider.analyze(code);
    }
    self.analyze_generic(code)
}
```

**Benefits**:
- Add new languages without code changes
- Customize behavior per language
- Support unlimited languages
- Hot-reload configuration

---

## Example: Adding Support for a New Language

### Step 1: Create Configuration File

```yaml
# config/languages/go.yaml
language: go
file_extensions:
  - .go

provider: tree-sitter-go

rules:
  - name: unused_import
    pattern: "import \\(.*?\\)"
    severity: warning
    message: "Unused import"
```

### Step 2: Create Provider (if needed)

```rust
pub struct GoProvider;

impl MyProvider for GoProvider {
    fn language(&self) -> &str {
        "go"
    }
    
    async fn process(&self, code: &str) -> Result<Output> {
        // Go-specific implementation
    }
}
```

### Step 3: Register Provider

```rust
let mut registry = ProviderRegistry::new();
registry.register("go", Arc::new(GoProvider));
```

### Step 4: Done!

The system now supports Go without any other changes.

---

## Related Documents

- `.kiro/specs/ricecoder-lsp/requirements.md` - LSP configuration requirements
- `.kiro/specs/ricecoder-completion/requirements.md` - Completion configuration requirements
- `.kiro/specs/ricecoder-refactoring/requirements.md` - Refactoring configuration requirements
- `.kiro/specs/LANGUAGE_AGNOSTIC_REFACTORING_SUMMARY.md` - Summary of all changes

---

*Last updated: December 4, 2025*
