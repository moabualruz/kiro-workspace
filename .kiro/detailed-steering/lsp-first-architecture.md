# LSP-First Architecture

**Purpose**: Implementing LSP-first provider priority across all ricecoder features. Ensures ricecoder leverages specialized, maintained language tools instead of building them internally.

## Core Principles

External LSP first for language-specific functionality. Graceful fallback through provider chain. Zero configuration (works out-of-the-box). Hot reload for LSP server availability changes. Leverage language community expertise.

## Provider Priority Chain

All ricecoder features MUST implement this priority (highest to lowest):

1. **External LSP Servers** → 2. **Configured Rules (YAML/JSON)** → 3. **Built-in Language Providers** → 4. **Generic Fallback**

| Priority | When to Use | Benefits |
|----------|-------------|----------|
| **1. External LSP** | Always check first | Language community expertise, automatic updates, specialized implementations, latest features |
| **2. Configured Rules** | When LSP unavailable | Customizable per project, no code changes, lightweight alternative |
| **3. Built-in Providers** | When LSP and config unavailable | Works without dependencies, predictable behavior, common operations |
| **4. Generic Fallback** | When all else fails | Works for any language, no language knowledge required, graceful degradation |

## Implementation Pattern

**Provider Registry**:

```rust
pub struct ProviderRegistry {
    lsp_providers: HashMap<String, Arc<dyn LspProvider>>,
    configured_providers: HashMap<String, Arc<dyn ConfiguredProvider>>,
    builtin_providers: HashMap<String, Arc<dyn BuiltinProvider>>,
    generic_provider: Arc<dyn GenericProvider>,
}
```

**LSP Provider Trait**:

```rust
pub trait LspProvider: Send + Sync {
    fn is_available(&self) -> bool;
    fn perform_operation(&self, operation: &Operation) -> Result<OperationResult>;
    fn on_availability_changed(&self, callback: Box<dyn Fn(bool)>);
}
```

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Provider Priority** | LSP → Config → Built-in → Generic | All language-specific operations |
| **LSP Detection** | Query ricecoder-lsp for available servers | Feature startup and periodically |
| **Fallback Handling** | Graceful degradation through chain | All provider operations |
| **Configuration** | YAML/JSON from ricecoder-storage | When LSP unavailable |
| **Hot Reload** | Detect changes without restart | Continuous monitoring |

## Decision Criteria

**Add LSP Support For**: Language-specific analysis (refactoring, completion, diagnostics), complex language features, community expertise benefits, latest language features

**Don't Require LSP For**: Generic text operations, simple pattern matching, language-agnostic transformations, basic fallback functionality

**Use Configuration For**: Custom rules per project, lightweight customization, simple transformations, when LSP unavailable

**Don't Use Configuration For**: Complex language analysis, features requiring language knowledge, operations better handled by LSP, performance-critical operations

## Integration Checklist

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

## Examples

**Refactoring Engine**: LSP refactoring → Configured rules → Built-in adapters → Generic text-based

**Code Completion**: LSP completion → Configured completion → Built-in completers → Generic pattern-based

**Code Analysis**: LSP diagnostics → Configured analysis → Built-in analyzers → Generic pattern-based

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "LSP", "language server", "provider", "ricecoder", "language-specific", "fallback", "hot reload"

**LSP-First Enforcement**:

- Prioritize external LSP servers over built-in providers
- Implement graceful fallback chains
- Ensure hot reload capabilities
- Validate provider registry patterns

## Conditional Loading

**Always Load When**: Working on ricecoder project, implementing language-specific features, building provider systems, designing LSP integrations

**Load When Needed** (trigger keywords in parentheses):

- **Architecture Design** (architecture, provider patterns): [architecture-standards.md](./architecture-standards.md)
- **Configuration Systems** (configuration, providers): [configuration-driven-architecture.md](./configuration-driven-architecture.md)
- **RiceCoder Development** (ricecoder, features): ricecoder specs
- **Language Support** (language, multi-language): [language-steering.md](./language-steering.md)

## See Also

**Project Resources**: [RiceCoder LSP Spec](../../.kiro/specs/ricecoder-lsp/) | [RiceCoder Refactoring Spec](../../.kiro/specs/ricecoder-refactoring-unified/) | [RiceCoder Architecture](../../projects/ricecoder/docs/architecture.md)

**Knowledge Base**: [LSP-First Patterns](../../learning/knowledge-base/architecture/lsp-first-patterns.md) | [Provider Patterns](../../learning/knowledge-base/patterns/provider-patterns.md) | [Language Server Integration](../../learning/knowledge-base/multi-language/lsp-integration.md)

**Best Practices**: [Provider Chain Implementation](../../learning/best-practices/architecture/provider-chains.md) | [Hot-Reload Systems](../../learning/best-practices/architecture/hot-reload-patterns.md) | [Language Detection](../../learning/best-practices/multi-language/language-detection.md)

**Templates**: [LSP Provider Templates](../../learning/templates/rust/lsp-providers/) | [Provider Registry Templates](../../learning/templates/application/provider-registry/)

**Related Standards**: [Architecture Standards](./architecture-standards.md) | [Configuration-Driven Architecture](./configuration-driven-architecture.md) | [Language Steering](./language-steering.md) | [Quality Standards](./quality-standards.md)
