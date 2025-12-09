# Getting Started: Language-Agnostic Architecture Implementation

**Date**: December 4, 2025

**Status**: Ready for Implementation

**First Task**: ricecoder-lsp Task 10 - Refactor for Language-Agnostic Architecture

---

## Quick Start

### 1. Understand the Architecture

Read these documents in order:
1. `.kiro/specs/LANGUAGE_AGNOSTIC_REFACTORING_SUMMARY.md` - Overview of changes
2. `.kiro/specs/CONFIGURATION_DRIVEN_ARCHITECTURE_GUIDE.md` - Implementation patterns
3. `.kiro/specs/ricecoder-lsp/design.md` - LSP-specific design

### 2. Review Current Implementation

The LSP implementation currently exists in `projects/ricecoder/crates/ricecoder-lsp/`:
- `src/semantic/` - Language-specific analyzers (Rust, TypeScript, Python)
- `src/diagnostics/` - Language-specific diagnostic rules
- `src/code_actions/` - Language-specific code actions

### 3. Start Refactoring

Begin with **Task 10.1: Refactor semantic analyzer to be language-agnostic**

---

## Task 10: Refactor for Language-Agnostic Architecture

### Task 10.1: Refactor Semantic Analyzer

**Objective**: Convert language-specific semantic analyzers to pluggable providers

**Steps**:

1. **Create Provider Trait**
   ```rust
   // src/semantic/provider.rs
   pub trait SemanticAnalyzerProvider: Send + Sync {
       fn language(&self) -> &str;
       fn analyze(&self, code: &str) -> Result<SemanticInfo>;
       fn get_symbols(&self, code: &str) -> Result<Vec<Symbol>>;
   }
   ```

2. **Create Generic Semantic Analyzer**
   ```rust
   // src/semantic/generic.rs
   pub struct GenericSemanticAnalyzer;
   
   impl GenericSemanticAnalyzer {
       pub fn analyze(&self, code: &str) -> Result<SemanticInfo> {
           // Generic, language-agnostic analysis
           // Works for any language
       }
   }
   ```

3. **Create Configuration Loader**
   ```rust
   // src/semantic/config.rs
   pub struct SemanticConfig {
       pub language: String,
       pub parser_plugin: Option<String>,
   }
   
   pub struct SemanticConfigLoader {
       providers: HashMap<String, Arc<dyn SemanticAnalyzerProvider>>,
   }
   ```

4. **Update Semantic Analyzer**
   ```rust
   // src/semantic/mod.rs
   pub struct SemanticAnalyzer {
       config_loader: Arc<SemanticConfigLoader>,
   }
   
   impl SemanticAnalyzer {
       pub fn analyze(&self, code: &str, language: &str) -> Result<SemanticInfo> {
           // Try provider first
           if let Some(provider) = self.config_loader.get_provider(language) {
               return provider.analyze(code);
           }
           // Fall back to generic
           GenericSemanticAnalyzer.analyze(code)
       }
   }
   ```

5. **Convert Existing Analyzers to Providers**
   - Move `src/semantic/rust_analyzer.rs` → implement `SemanticAnalyzerProvider`
   - Move `src/semantic/typescript_analyzer.rs` → implement `SemanticAnalyzerProvider`
   - Move `src/semantic/python_analyzer.rs` → implement `SemanticAnalyzerProvider`

6. **Update Tests**
   - Test generic analyzer works for any language
   - Test provider is used when available
   - Test fallback when provider not available

**Acceptance Criteria**:
- [ ] `SemanticAnalyzerProvider` trait is defined
- [ ] Generic semantic analyzer works for any language
- [ ] Configuration loader loads providers
- [ ] Existing analyzers implement provider trait
- [ ] All tests pass
- [ ] No clippy warnings

---

### Task 10.2: Refactor Diagnostics Engine

**Objective**: Convert language-specific diagnostic rules to configuration-driven

**Steps**:

1. **Create Diagnostics Provider Trait**
   ```rust
   // src/diagnostics/provider.rs
   pub trait DiagnosticsProvider: Send + Sync {
       fn language(&self) -> &str;
       fn generate_diagnostics(&self, ast: &Ast) -> Vec<Diagnostic>;
       fn suggest_code_actions(&self, diagnostic: &Diagnostic) -> Vec<CodeAction>;
   }
   ```

2. **Create Rule Engine**
   ```rust
   // src/diagnostics/rule_engine.rs
   pub struct DiagnosticRule {
       pub name: String,
       pub pattern: String,
       pub severity: DiagnosticSeverity,
       pub message: String,
   }
   
   pub struct RuleEngine {
       rules: Vec<DiagnosticRule>,
   }
   
   impl RuleEngine {
       pub fn apply(&self, code: &str) -> Vec<Diagnostic> {
           // Apply rules to code
       }
   }
   ```

3. **Create Configuration Loader**
   ```rust
   // src/diagnostics/config.rs
   pub struct DiagnosticsConfig {
       pub language: String,
       pub rules: Vec<DiagnosticRule>,
   }
   
   pub struct DiagnosticsConfigLoader {
       providers: HashMap<String, Arc<dyn DiagnosticsProvider>>,
   }
   ```

4. **Update Diagnostics Engine**
   ```rust
   // src/diagnostics/mod.rs
   pub struct DiagnosticsEngine {
       config_loader: Arc<DiagnosticsConfigLoader>,
   }
   
   impl DiagnosticsEngine {
       pub fn generate_diagnostics(&self, ast: &Ast, language: &str) -> Vec<Diagnostic> {
           // Try provider first
           if let Some(provider) = self.config_loader.get_provider(language) {
               return provider.generate_diagnostics(ast);
           }
           // Fall back to generic
           vec![]  // No diagnostics for unconfigured language
       }
   }
   ```

5. **Convert Existing Rules to Configuration**
   - Extract Rust diagnostic rules → `config/languages/rust.yaml`
   - Extract TypeScript diagnostic rules → `config/languages/typescript.yaml`
   - Extract Python diagnostic rules → `config/languages/python.yaml`

6. **Update Tests**
   - Test rule engine applies rules correctly
   - Test provider is used when available
   - Test configuration loading and validation

**Acceptance Criteria**:
- [ ] `DiagnosticsProvider` trait is defined
- [ ] Rule engine applies rules from configuration
- [ ] Configuration loader loads providers
- [ ] Existing rules are converted to configuration
- [ ] All tests pass
- [ ] No clippy warnings

---

### Task 10.3: Refactor Code Actions

**Objective**: Convert language-specific code actions to configuration-driven

**Steps**:

1. **Create Code Action Provider Trait**
   ```rust
   // src/code_actions/provider.rs
   pub trait CodeActionProvider: Send + Sync {
       fn language(&self) -> &str;
       fn suggest_code_actions(&self, diagnostic: &Diagnostic) -> Vec<CodeAction>;
   }
   ```

2. **Create Transformation Engine**
   ```rust
   // src/code_actions/transformation.rs
   pub struct CodeActionTemplate {
       pub name: String,
       pub title: String,
       pub from_pattern: String,
       pub to_pattern: String,
   }
   
   pub struct TransformationEngine {
       templates: Vec<CodeActionTemplate>,
   }
   
   impl TransformationEngine {
       pub fn apply(&self, code: &str, template: &str) -> Result<String> {
           // Apply transformation template
       }
   }
   ```

3. **Create Configuration Loader**
   ```rust
   // src/code_actions/config.rs
   pub struct CodeActionConfig {
       pub language: String,
       pub actions: Vec<CodeActionTemplate>,
   }
   ```

4. **Update Code Actions Engine**
   ```rust
   // src/code_actions/mod.rs
   pub struct CodeActionsEngine {
       config_loader: Arc<CodeActionConfigLoader>,
   }
   
   impl CodeActionsEngine {
       pub fn suggest_code_actions(&self, diagnostic: &Diagnostic, language: &str) -> Vec<CodeAction> {
           // Try provider first
           if let Some(provider) = self.config_loader.get_provider(language) {
               return provider.suggest_code_actions(diagnostic);
           }
           // Fall back to generic
           vec![]
       }
   }
   ```

5. **Convert Existing Actions to Configuration**
   - Extract Rust code actions → `config/languages/rust.yaml`
   - Extract TypeScript code actions → `config/languages/typescript.yaml`
   - Extract Python code actions → `config/languages/python.yaml`

6. **Update Tests**
   - Test transformation engine applies templates
   - Test provider is used when available
   - Test configuration loading

**Acceptance Criteria**:
- [ ] `CodeActionProvider` trait is defined
- [ ] Transformation engine applies templates
- [ ] Configuration loader loads providers
- [ ] Existing actions are converted to configuration
- [ ] All tests pass
- [ ] No clippy warnings

---

### Task 10.4: Create Language Configuration Schema

**Objective**: Define YAML/JSON schema for language configuration

**Steps**:

1. **Create Configuration Schema**
   ```yaml
   # config/schema/language.schema.yaml
   $schema: http://json-schema.org/draft-07/schema#
   type: object
   required:
     - language
     - file_extensions
   properties:
     language:
       type: string
       description: Language identifier (e.g., "rust", "typescript")
     file_extensions:
       type: array
       items:
         type: string
       description: File extensions for this language
     parser_plugin:
       type: string
       description: Reference to parser plugin
     diagnostic_rules:
       type: array
       items:
         type: object
         properties:
           name:
             type: string
           pattern:
             type: string
           severity:
             enum: [error, warning, info]
           message:
             type: string
     code_actions:
       type: array
       items:
         type: object
         properties:
           name:
             type: string
           title:
             type: string
           from_pattern:
             type: string
           to_pattern:
             type: string
   ```

2. **Create Example Configurations**
   ```yaml
   # config/languages/rust.yaml
   language: rust
   file_extensions:
     - .rs
     - .toml
   parser_plugin: tree-sitter-rust
   diagnostic_rules:
     - name: unused_variable
       pattern: "let \\w+ ="
       severity: warning
       message: "Unused variable"
   code_actions:
     - name: remove_unused
       title: "Remove unused variable"
       from_pattern: "let \\w+ = .*;"
       to_pattern: ""
   ```

3. **Create Configuration Validator**
   ```rust
   // src/config/validator.rs
   pub struct ConfigValidator;
   
   impl ConfigValidator {
       pub fn validate(config: &LanguageConfig) -> Result<()> {
           // Validate against schema
       }
   }
   ```

4. **Create Configuration Loader**
   ```rust
   // src/config/loader.rs
   pub struct ConfigLoader;
   
   impl ConfigLoader {
       pub fn load_from_file(path: &Path) -> Result<LanguageConfig> {
           // Load YAML/JSON
           // Validate
           // Return config
       }
       
       pub fn load_from_directory(path: &Path) -> Result<Vec<LanguageConfig>> {
           // Load all configs from directory
       }
   }
   ```

5. **Create Documentation**
   - Document configuration format
   - Document all configuration options
   - Provide examples for common languages

**Acceptance Criteria**:
- [ ] Schema is defined and documented
- [ ] Example configurations provided
- [ ] Validator validates configurations
- [ ] Loader loads configurations from files
- [ ] All tests pass

---

### Task 10.5: Update LSP Server Configuration Management

**Objective**: Integrate configuration loading into LSP server

**Steps**:

1. **Update LSP Server Initialization**
   ```rust
   // src/server.rs
   pub struct LspServer {
       config_loader: Arc<ConfigLoader>,
       semantic_analyzer: Arc<SemanticAnalyzer>,
       diagnostics_engine: Arc<DiagnosticsEngine>,
       code_actions_engine: Arc<CodeActionsEngine>,
   }
   
   impl LspServer {
       pub async fn initialize(&mut self, params: InitializeParams) -> Result<InitializeResult> {
           // Load language configurations
           self.config_loader.load_from_directory("config/languages")?;
           // Initialize engines with config
           Ok(InitializeResult { ... })
       }
   }
   ```

2. **Implement Configuration Hot-Reload**
   ```rust
   // src/server.rs
   pub async fn reload_configuration(&mut self) -> Result<()> {
       // Reload language configurations
       self.config_loader.reload("config/languages")?;
       // Update engines
       Ok(())
   }
   ```

3. **Add Configuration Validation**
   ```rust
   // src/server.rs
   pub fn validate_configuration(&self) -> Result<()> {
       // Validate all loaded configurations
   }
   ```

4. **Update Request Handlers**
   ```rust
   // src/server.rs
   pub async fn handle_hover(&self, params: HoverParams) -> Result<Option<Hover>> {
       let language = self.detect_language(&params.text_document.uri)?;
       // Use language-specific provider if available
       self.semantic_analyzer.get_hover_info(&code, &language)
   }
   ```

5. **Update Tests**
   - Test configuration loading on startup
   - Test hot-reload without restart
   - Test configuration validation
   - Test language detection

**Acceptance Criteria**:
- [ ] Configuration is loaded on server startup
- [ ] Hot-reload works without restart
- [ ] Configuration validation works
- [ ] All request handlers use language parameter
- [ ] All tests pass

---

### Task 10.6: Write Property Tests

**Objective**: Add property tests for configuration-driven behavior

**Steps**:

1. **Create Property Test File**
   ```rust
   // tests/lsp_configuration_driven_properties.rs
   use proptest::prelude::*;
   
   #[test]
   fn prop_configured_language_uses_provider() {
       // For any configured language, provider should be used
   }
   
   #[test]
   fn prop_unconfigured_language_uses_fallback() {
       // For any unconfigured language, fallback should be used
   }
   
   #[test]
   fn prop_configuration_reload_preserves_state() {
       // Reloading configuration should preserve server state
   }
   
   #[test]
   fn prop_invalid_configuration_rejected() {
       // Invalid configurations should be rejected with clear errors
   }
   ```

2. **Implement Property Generators**
   ```rust
   // Generate random language configurations
   fn arb_language_config() -> impl Strategy<Value = LanguageConfig> {
       // Generate valid language configurations
   }
   
   // Generate random diagnostic rules
   fn arb_diagnostic_rule() -> impl Strategy<Value = DiagnosticRule> {
       // Generate valid diagnostic rules
   }
   ```

3. **Run Property Tests**
   ```bash
   cargo test --test lsp_configuration_driven_properties -- --nocapture
   ```

**Acceptance Criteria**:
- [ ] Property tests for configuration-driven behavior
- [ ] Property tests for fallback behavior
- [ ] Property tests for hot-reload
- [ ] Property tests for validation
- [ ] All tests pass (100+ iterations)

---

### Task 10.7: Update Integration Tests

**Objective**: Update integration tests for configuration-driven approach

**Steps**:

1. **Test Multi-Language Support**
   ```rust
   #[tokio::test]
   async fn test_lsp_with_multiple_languages() {
       // Load configurations for multiple languages
       // Test each language works correctly
   }
   ```

2. **Test Configuration Loading**
   ```rust
   #[tokio::test]
   async fn test_configuration_loading() {
       // Test loading configurations from files
       // Test validation
       // Test error handling
   }
   ```

3. **Test Hot-Reload**
   ```rust
   #[tokio::test]
   async fn test_configuration_hot_reload() {
       // Load initial configuration
       // Modify configuration file
       // Reload configuration
       // Verify new configuration is used
   }
   ```

4. **Test Fallback Behavior**
   ```rust
   #[tokio::test]
   async fn test_unconfigured_language_fallback() {
       // Test that unconfigured language uses fallback
       // Verify fallback provides basic functionality
   }
   ```

**Acceptance Criteria**:
- [ ] Integration tests for multi-language support
- [ ] Integration tests for configuration loading
- [ ] Integration tests for hot-reload
- [ ] Integration tests for fallback
- [ ] All tests pass

---

### Task 10.8: Update Documentation

**Objective**: Document configuration-driven architecture

**Steps**:

1. **Update API Documentation**
   - Document `SemanticAnalyzerProvider` trait
   - Document `DiagnosticsProvider` trait
   - Document `CodeActionProvider` trait
   - Document configuration structures

2. **Create Configuration Guide**
   - Document configuration file format
   - Document all configuration options
   - Provide examples for common languages
   - Document how to add new language support

3. **Create Migration Guide**
   - Document how to migrate from hardcoded to configuration-driven
   - Provide examples
   - Document breaking changes

4. **Update README**
   - Update project README with new architecture
   - Link to configuration guide
   - Provide quick start examples

**Acceptance Criteria**:
- [ ] API documentation is complete
- [ ] Configuration guide is complete
- [ ] Migration guide is complete
- [ ] README is updated
- [ ] All links are valid

---

### Task 10.9: Final Checkpoint

**Objective**: Ensure all tests pass with new architecture

**Steps**:

1. **Run Full Test Suite**
   ```bash
   cargo test --all
   ```

2. **Run Clippy**
   ```bash
   cargo clippy --all -- -D warnings
   ```

3. **Run Property Tests**
   ```bash
   cargo test --test '*properties*'
   ```

4. **Check Code Coverage**
   ```bash
   cargo tarpaulin --out Html
   ```

5. **Verify Backward Compatibility**
   - Ensure existing code still works
   - Ensure no breaking changes to public API

**Acceptance Criteria**:
- [ ] All tests pass
- [ ] No clippy warnings
- [ ] All property tests pass (100+ iterations)
- [ ] Code coverage maintained
- [ ] Backward compatibility verified

---

## Implementation Tips

### 1. Start Small
- Begin with Task 10.1 (semantic analyzer)
- Get it working before moving to next task
- Each task builds on previous

### 2. Test Frequently
- Run tests after each change
- Use property tests to catch edge cases
- Maintain high code coverage

### 3. Document as You Go
- Add doc comments to new code
- Update design document with implementation details
- Keep track of decisions

### 4. Review Regularly
- Get code review after each task
- Discuss design decisions
- Ensure alignment with architecture

### 5. Refactor Incrementally
- Don't try to refactor everything at once
- Make small, testable changes
- Verify each change works

---

## Common Pitfalls to Avoid

❌ **Don't**: Hardcode language-specific logic
✅ **Do**: Use configuration and providers

❌ **Don't**: Use `Language` enum
✅ **Do**: Use `language: &str` parameter

❌ **Don't**: Require configuration
✅ **Do**: Make configuration optional with fallback

❌ **Don't**: Ignore configuration errors
✅ **Do**: Validate and report errors clearly

❌ **Don't**: Restart server to reload configuration
✅ **Do**: Implement hot-reload

---

## Resources

- `.kiro/specs/ricecoder-lsp/requirements.md` - LSP requirements
- `.kiro/specs/ricecoder-lsp/design.md` - LSP design
- `.kiro/specs/CONFIGURATION_DRIVEN_ARCHITECTURE_GUIDE.md` - Implementation guide
- `.kiro/specs/LANGUAGE_AGNOSTIC_REFACTORING_SUMMARY.md` - Overview of changes

---

## Questions?

Refer to:
1. `.kiro/specs/CONFIGURATION_DRIVEN_ARCHITECTURE_GUIDE.md` - Common patterns and best practices
2. `.kiro/specs/REVIEW_CHECKLIST.md` - Review questions and next steps
3. `.kiro/specs/ricecoder-lsp/design.md` - LSP-specific design details

---

*Last updated: December 4, 2025*
