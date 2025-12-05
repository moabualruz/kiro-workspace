# LSP-First Architecture Steering

**Purpose**: High-level guidance for implementing LSP-first provider priority across all ricecoder features. Ensures ricecoder leverages specialized, maintained language tools instead of building them internally.

**Scope**: All ricecoder features that require language-specific functionality (refactoring, completion, analysis, etc.)

**Last Updated**: December 5, 2025

---

## Core Principles

1. **External LSP First**: Always attempt to use external LSP servers for language-specific functionality
2. **Graceful Fallback**: Fall back through provider chain when LSP is unavailable or fails
3. **Zero Configuration**: Work out-of-the-box with available LSP servers; configuration is optional
4. **Hot Reload**: Detect LSP server availability changes without restart
5. **Specialization**: Leverage language community expertise instead of building in-house solutions

---

## Provider Priority Chain

All ricecoder features MUST implement this provider priority (highest to lowest):

```
1. External LSP Servers
   ↓ (If unavailable or fails)
2. Configured Rules (YAML/JSON)
   ↓ (If unavailable or fails)
3. Built-in Language Providers
   ↓ (If unavailable or fails)
4. Generic Fallback
```

### Priority 1: External LSP Servers

**When to use**: Always check first

**How to use**:
- Query ricecoder-lsp for available LSP servers
- Delegate language-specific operations to LSP
- Handle LSP failures gracefully
- Support multiple LSP servers per language

**Benefits**:
- Leverage language community expertise
- Automatic updates with language ecosystem
- Specialized, maintained implementations
- Support for latest language features

### Priority 2: Configured Rules

**When to use**: When LSP is unavailable

**How to use**:
- Load configuration from ricecoder-storage
- Apply configured rules and transformations
- Support YAML/JSON configuration format
- Enable runtime customization

**Benefits**:
- Customizable behavior per project
- No code changes needed
- Lightweight alternative to LSP
- Good for simple use cases

### Priority 3: Built-in Language Providers

**When to use**: When LSP and configuration are unavailable

**How to use**:
- Use language-specific adapters (Rust, TypeScript, Python)
- Implement basic language support
- Handle common patterns
- Provide reasonable defaults

**Benefits**:
- Works without external dependencies
- Predictable behavior
- Good for common operations
- Fallback for unsupported languages

### Priority 4: Generic Fallback

**When to use**: When all else fails

**How to use**:
- Use text-based pattern matching
- Apply generic transformations
- Provide basic functionality
- Never fail completely

**Benefits**:
- Works for any language
- No language knowledge required
- Better than nothing
- Enables graceful degradation

---

## Implementation Pattern

### 1. Provider Registry

```rust
pub struct ProviderRegistry {
    lsp_providers: HashMap<String, Arc<dyn LspProvider>>,
    configured_providers: HashMap<String, Arc<dyn ConfiguredProvider>>,
    builtin_providers: HashMap<String, Arc<dyn BuiltinProvider>>,
    generic_provider: Arc<dyn GenericProvider>,
}

impl ProviderRegistry {
    pub fn get_provider(&self, language: &str) -> Arc<dyn Provider> {
        // Try LSP first
        if let Some(provider) = self.lsp_providers.get(language) {
            return provider.clone();
        }
        
        // Try configured rules
        if let Some(provider) = self.configured_providers.get(language) {
            return provider.clone();
        }
        
        // Try built-in
        if let Some(provider) = self.builtin_providers.get(language) {
            return provider.clone();
        }
        
        // Fall back to generic
        self.generic_provider.clone()
    }
}
```

### 2. LSP Provider Trait

```rust
pub trait LspProvider: Send + Sync {
    fn is_available(&self) -> bool;
    fn perform_operation(&self, operation: &Operation) -> Result<OperationResult>;
    fn on_availability_changed(&self, callback: Box<dyn Fn(bool)>);
}
```

### 3. Hot Reload Support

```rust
pub struct ProviderWatcher {
    registry: Arc<ProviderRegistry>,
    lsp_monitor: Arc<LspMonitor>,
}

impl ProviderWatcher {
    pub async fn watch(&self) {
        loop {
            // Check for LSP server availability changes
            let available = self.lsp_monitor.check_availability().await;
            self.registry.update_lsp_availability(available);
            
            // Check for configuration changes
            let config = self.registry.load_configuration().await;
            self.registry.update_configuration(config);
            
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }
}
```

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Provider Priority** | LSP → Config → Built-in → Generic | All language-specific operations |
| **LSP Detection** | Query ricecoder-lsp for available servers | Feature startup and periodically |
| **Fallback Handling** | Graceful degradation through chain | All provider operations |
| **Configuration** | YAML/JSON from ricecoder-storage | When LSP unavailable |
| **Hot Reload** | Detect changes without restart | Continuous monitoring |

---

## Decision Criteria

### When to Add LSP Support

✅ **Add LSP support for**:
- Language-specific analysis (refactoring, completion, diagnostics)
- Complex language features (macros, generics, type inference)
- Features that benefit from language community expertise
- Operations that need latest language features

❌ **Don't require LSP for**:
- Generic text operations
- Simple pattern matching
- Language-agnostic transformations
- Basic fallback functionality

### When to Use Configuration

✅ **Use configuration for**:
- Custom rules per project
- Lightweight customization
- Simple transformations
- When LSP is unavailable

❌ **Don't use configuration for**:
- Complex language analysis
- Features requiring language knowledge
- Operations better handled by LSP
- Performance-critical operations

---

## Integration Checklist

For each ricecoder feature that needs language support:

- [ ] Query ricecoder-lsp for available LSP servers
- [ ] Implement LSP provider trait
- [ ] Add LSP to provider registry (priority 1)
- [ ] Implement configuration provider (priority 2)
- [ ] Implement built-in providers (priority 3)
- [ ] Implement generic fallback (priority 4)
- [ ] Add hot reload monitoring
- [ ] Test all provider chains
- [ ] Document LSP requirements
- [ ] Add configuration examples

---

## Examples

### Refactoring Engine

```
1. Check for LSP refactoring support
   ↓ (If available, use LSP)
2. Load configured refactoring rules
   ↓ (If available, use config)
3. Use built-in language adapters
   ↓ (If available, use built-in)
4. Use generic text-based refactoring
```

### Code Completion

```
1. Check for LSP completion support
   ↓ (If available, use LSP)
2. Load configured completion rules
   ↓ (If available, use config)
3. Use built-in language completers
   ↓ (If available, use built-in)
4. Use generic pattern-based completion
```

### Code Analysis

```
1. Check for LSP diagnostics
   ↓ (If available, use LSP)
2. Load configured analysis rules
   ↓ (If available, use config)
3. Use built-in language analyzers
   ↓ (If available, use built-in)
4. Use generic pattern-based analysis
```

---

## See Also

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Configuration-Driven Architecture**: [.kiro/steering/configuration-driven-architecture.md](./configuration-driven-architecture.md)
- **ricecoder-lsp Spec**: [.kiro/specs/ricecoder-lsp/](../../.kiro/specs/ricecoder-lsp/)
- **ricecoder-refactoring Spec**: [.kiro/specs/ricecoder-refactoring-unified/](../../.kiro/specs/ricecoder-refactoring-unified/)

---

**For detailed guidance, examples, implementation details, and best practices, see the [LSP-First Architecture Guide](../../knowledge-base/lsp-first-architecture/).**

*Last updated: December 5, 2025*
