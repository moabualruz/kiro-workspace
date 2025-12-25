# Registry Pattern for Extensibility

## Overview

The Registry Pattern provides a central catalog for managing implementations, enabling extensible architectures that adhere to the Open/Closed Principle (OCP). It decouples client code from concrete implementations through dynamic lookup.

**Core Concept:** A registry maintains a mapping of keys to implementations, allowing runtime discovery and selection without hardcoded dependencies.

---

## 1. What Is Registry Pattern

### Definition

A **registry** is a centralized storage mechanism that:
- Maps unique identifiers (keys) to implementations
- Provides lookup/discovery APIs
- Supports registration/deregistration operations
- Acts as a single source of truth for available implementations

### Key Characteristics

| Aspect | Description |
|--------|-------------|
| **Central Catalog** | Single point for managing all implementations |
| **Open/Closed Support** | Add implementations without modifying registry code |
| **Decoupling** | Clients depend on registry interface, not concrete types |
| **Dynamic Discovery** | Implementations found at runtime, not compile-time |

### Relationship to Design Principles

```
Open/Closed Principle (OCP)
    ↓
Registry Pattern
    ↓
Plugin Architecture
```

- **Open for Extension:** New implementations register themselves
- **Closed for Modification:** Registry code unchanged when adding implementations

---

## 2. Use Cases

### Plugin Systems

**Problem:** Allow third-party extensions without recompiling core.

**Solution:** Plugins register handlers/commands at initialization.

```
Application startup
    → Load plugins (dynamic libraries)
    → Each plugin calls Registry.register()
    → Core uses Registry.get() for execution
```

### Provider Registration

**Examples:**
- **LLM Providers:** OpenAI, Anthropic, Local models
- **Storage Backends:** S3, local filesystem, database
- **Authentication:** OAuth, SAML, API keys

**Pattern:**
```rust
// Each provider registers itself
LLMProviderRegistry::register("openai", OpenAIProvider::new());
LLMProviderRegistry::register("anthropic", AnthropicProvider::new());

// Client code
let provider = LLMProviderRegistry::get(config.provider_name)?;
provider.complete(prompt).await?;
```

### Tool/Command Discovery

**Use Case:** CLI tools, agent commands, API endpoints

**Pattern:**
```rust
// Auto-registered at compile time (linkme)
#[distributed_slice(TOOL_REGISTRY)]
static GREP_TOOL: ToolDescriptor = ToolDescriptor {
    name: "grep",
    handler: grep_handler,
};

// Runtime usage
let tool = TOOL_REGISTRY.iter().find(|t| t.name == "grep")?;
(tool.handler)(args).await?;
```

### Factory Registration

**Problem:** Create objects by type identifier without switch statements.

**Solution:**
```rust
// Register factories
FactoryRegistry::register("http", HttpClient::create);
FactoryRegistry::register("grpc", GrpcClient::create);

// Use
let client = FactoryRegistry::create(protocol_type, config)?;
```

### Event Handler Registration

**Pattern:** Pub/Sub systems, webhooks, observers

```rust
EventRegistry::on("user.created", send_welcome_email);
EventRegistry::on("user.created", update_analytics);

// Trigger
EventRegistry::dispatch("user.created", user_data).await?;
```

---

## 3. Implementation Approaches

### a. Manual Registration

**Mechanism:** Explicit `register()` calls in initialization code.

**Pros:**
- Full control over registration timing
- Clear dependency graph
- Easy to debug

**Cons:**
- Must remember to register each implementation
- Centralized registration code couples to all implementations

**Example:**
```rust
pub struct LLMRegistry {
    providers: HashMap<String, Box<dyn LLMProvider>>,
}

impl LLMRegistry {
    pub fn register(&mut self, name: &str, provider: Box<dyn LLMProvider>) {
        self.providers.insert(name.to_string(), provider);
    }
    
    pub fn get(&self, name: &str) -> Option<&dyn LLMProvider> {
        self.providers.get(name).map(|b| &**b)
    }
}

// Usage
fn init_registry(registry: &mut LLMRegistry) {
    registry.register("openai", Box::new(OpenAIProvider::new()));
    registry.register("anthropic", Box::new(AnthropicProvider::new()));
}
```

---

### b. Auto-Discovery (Link-Time)

**Mechanism:** Compiler/linker collects distributed static data.

**Rust Crates:**
- **`inventory`:** Collects items across crates at link time
- **`linkme`:** Distributed slice pattern (faster than inventory)

**Pros:**
- No central registration code
- Implementations self-register
- Compile-time discovery

**Cons:**
- Platform-specific linker behavior
- Harder to control initialization order

**Example (linkme):**
```rust
use linkme::distributed_slice;

#[distributed_slice]
pub static TOOL_REGISTRY: [ToolDescriptor] = [..];

pub struct ToolDescriptor {
    pub name: &'static str,
    pub handler: fn(Args) -> Result<Output>,
}

// In separate module/crate
#[distributed_slice(TOOL_REGISTRY)]
static GREP_TOOL: ToolDescriptor = ToolDescriptor {
    name: "grep",
    handler: grep_handler,
};

#[distributed_slice(TOOL_REGISTRY)]
static FIND_TOOL: ToolDescriptor = ToolDescriptor {
    name: "find",
    handler: find_handler,
};

// Usage
pub fn execute_tool(name: &str, args: Args) -> Result<Output> {
    let tool = TOOL_REGISTRY.iter()
        .find(|t| t.name == name)
        .ok_or_else(|| Error::ToolNotFound)?;
    (tool.handler)(args)
}
```

**Example (inventory):**
```rust
use inventory;

pub trait Command {
    fn name(&self) -> &str;
    fn execute(&self, args: Vec<String>) -> Result<()>;
}

inventory::collect!(Box<dyn Command>);

// In separate module
struct ListCommand;
impl Command for ListCommand {
    fn name(&self) -> &str { "list" }
    fn execute(&self, args: Vec<String>) -> Result<()> { /* ... */ }
}

inventory::submit! {
    Box::new(ListCommand) as Box<dyn Command>
}

// Usage
fn find_command(name: &str) -> Option<&'static Box<dyn Command>> {
    inventory::iter::<Box<dyn Command>>()
        .find(|cmd| cmd.name() == name)
}
```

---

### c. Auto-Discovery (Runtime)

**Mechanism:** Reflection, decorators, classpath scanning.

**Languages:** Python, Java, C#, JavaScript

**Pros:**
- Highly dynamic
- Can load plugins from filesystem
- No compile-time dependency

**Cons:**
- Runtime overhead
- Type safety harder to enforce
- Initialization timing issues

**Example (Python decorators):**
```python
# Registry implementation
_tool_registry = {}

def register_tool(name):
    def decorator(func):
        _tool_registry[name] = func
        return func
    return decorator

def get_tool(name):
    return _tool_registry.get(name)

# Usage
@register_tool("grep")
def grep_handler(args):
    # Implementation
    pass

@register_tool("find")
def find_handler(args):
    # Implementation
    pass

# Execution
tool = get_tool("grep")
tool(args)
```

**Example (Java reflection):**
```java
// Scan classpath for @Tool annotations
public class ToolRegistry {
    private Map<String, Method> tools = new HashMap<>();
    
    public void scanPackage(String packageName) {
        Reflections reflections = new Reflections(packageName);
        Set<Method> methods = reflections.getMethodsAnnotatedWith(Tool.class);
        
        for (Method method : methods) {
            Tool annotation = method.getAnnotation(Tool.class);
            tools.put(annotation.name(), method);
        }
    }
}

// Usage
@Tool(name = "grep")
public static Result grepHandler(Args args) { /* ... */ }
```

---

### d. Configuration-Based

**Mechanism:** External config file lists implementations to load.

**Pros:**
- Runtime reconfiguration
- Feature toggles without recompile
- Clear audit trail

**Cons:**
- Configuration drift risk
- Must parse/validate config
- Error handling at runtime

**Example (YAML config):**
```yaml
# providers.yaml
llm_providers:
  - name: openai
    class: com.example.OpenAIProvider
    enabled: true
  - name: anthropic
    class: com.example.AnthropicProvider
    enabled: true
  - name: local
    class: com.example.LocalProvider
    enabled: false
```

```rust
// Registry loader
pub fn load_from_config(path: &Path) -> Result<LLMRegistry> {
    let config: ProviderConfig = parse_yaml(path)?;
    let mut registry = LLMRegistry::new();
    
    for provider in config.llm_providers {
        if !provider.enabled {
            continue;
        }
        
        let instance = create_provider(&provider.class, &provider.name)?;
        registry.register(&provider.name, instance);
    }
    
    Ok(registry)
}
```

---

## 4. Registry API Design

### Core Operations

```rust
pub trait Registry<K, V> {
    /// Register implementation with key
    fn register(&mut self, key: K, value: V) -> Result<()>;
    
    /// Retrieve implementation by key
    fn get(&self, key: &K) -> Option<&V>;
    
    /// Retrieve mutable reference
    fn get_mut(&mut self, key: &K) -> Option<&mut V>;
    
    /// List all registered keys
    fn list(&self) -> Vec<&K>;
    
    /// Check if key exists
    fn contains(&self, key: &K) -> bool;
    
    /// Remove implementation (if mutable)
    fn unregister(&mut self, key: &K) -> Option<V>;
    
    /// Iterate all entries
    fn iter(&self) -> impl Iterator<Item = (&K, &V)>;
}
```

### Extended Operations

```rust
pub trait RegistryExt<K, V>: Registry<K, V> {
    /// Register with conflict handling
    fn register_or_replace(&mut self, key: K, value: V) -> Option<V>;
    
    /// Register only if key absent
    fn register_if_absent(&mut self, key: K, value: V) -> Result<()>;
    
    /// Batch registration
    fn register_batch(&mut self, entries: Vec<(K, V)>) -> Result<()>;
    
    /// Filter registered entries
    fn filter<F>(&self, predicate: F) -> Vec<&V>
    where
        F: Fn(&K, &V) -> bool;
    
    /// Clear all registrations
    fn clear(&mut self);
}
```

### Metadata Support

```rust
pub struct RegistryEntry<V> {
    pub value: V,
    pub metadata: Metadata,
}

pub struct Metadata {
    pub description: String,
    pub version: String,
    pub tags: Vec<String>,
    pub enabled: bool,
}

impl<K, V> Registry<K, V> {
    pub fn register_with_metadata(
        &mut self,
        key: K,
        value: V,
        metadata: Metadata,
    ) -> Result<()>;
    
    pub fn get_metadata(&self, key: &K) -> Option<&Metadata>;
}
```

---

## 5. Type Safety Patterns

### a. Generic Registries with Trait Bounds

**Goal:** Type-safe registry for specific trait implementations.

```rust
pub struct TypedRegistry<T: Provider> {
    providers: HashMap<String, Box<T>>,
}

impl<T: Provider> TypedRegistry<T> {
    pub fn register(&mut self, name: String, provider: Box<T>) {
        self.providers.insert(name, provider);
    }
    
    pub fn get(&self, name: &str) -> Option<&T> {
        self.providers.get(name).map(|b| &**b)
    }
}

// Usage - only LLMProvider implementations allowed
let mut registry: TypedRegistry<dyn LLMProvider> = TypedRegistry::new();
registry.register("openai".into(), Box::new(OpenAIProvider));
```

**Benefits:**
- Compile-time type checking
- No runtime casting
- Clear API contracts

---

### b. Type-Erased Registries with Downcasting

**Goal:** Store heterogeneous types, downcast at usage.

```rust
use std::any::{Any, TypeId};

pub struct AnyRegistry {
    items: HashMap<String, Box<dyn Any>>,
}

impl AnyRegistry {
    pub fn register<T: Any>(&mut self, key: String, value: T) {
        self.items.insert(key, Box::new(value));
    }
    
    pub fn get<T: Any>(&self, key: &str) -> Option<&T> {
        self.items.get(key)?.downcast_ref::<T>()
    }
    
    pub fn get_mut<T: Any>(&mut self, key: &str) -> Option<&mut T> {
        self.items.get_mut(key)?.downcast_mut::<T>()
    }
}

// Usage
let mut registry = AnyRegistry::new();
registry.register("config".into(), AppConfig::default());
registry.register("cache".into(), Cache::new());

let config = registry.get::<AppConfig>("config")?; // Type-safe retrieval
```

**Trade-offs:**
- Runtime type checking (panic risk)
- Flexible storage
- Useful for plugin systems with diverse types

---

### c. Enum-Based Registries (Closed Set)

**Goal:** Fixed set of known types with exhaustive matching.

```rust
pub enum Provider {
    OpenAI(OpenAIProvider),
    Anthropic(AnthropicProvider),
    Local(LocalProvider),
}

pub struct ProviderRegistry {
    providers: HashMap<String, Provider>,
}

impl ProviderRegistry {
    pub fn get(&self, name: &str) -> Option<&Provider> {
        self.providers.get(name)
    }
    
    pub fn execute(&self, name: &str, prompt: &str) -> Result<String> {
        match self.get(name)? {
            Provider::OpenAI(p) => p.complete(prompt),
            Provider::Anthropic(p) => p.complete(prompt),
            Provider::Local(p) => p.complete(prompt),
        }
    }
}
```

**Benefits:**
- Exhaustive match checking
- No dynamic dispatch overhead
- Clear type enumeration

**Limitations:**
- Cannot add types without modifying enum
- Not suitable for plugin architectures

---

## 6. Testing Registries

### Isolated Test Registries

**Problem:** Tests interfere with each other via shared global registry.

**Solution:** Per-test registry instances.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    fn create_test_registry() -> LLMRegistry {
        let mut registry = LLMRegistry::new();
        registry.register("mock", Box::new(MockProvider::new()));
        registry
    }
    
    #[test]
    fn test_provider_execution() {
        let registry = create_test_registry();
        let provider = registry.get("mock").unwrap();
        assert_eq!(provider.complete("test"), Ok("mocked".into()));
    }
    
    #[test]
    fn test_provider_not_found() {
        let registry = create_test_registry();
        assert!(registry.get("nonexistent").is_none());
    }
}
```

---

### Mock Implementation Injection

**Pattern:** Replace real implementations with test doubles.

```rust
pub struct TestableService {
    llm_registry: Arc<LLMRegistry>,
}

impl TestableService {
    // Production constructor
    pub fn new() -> Self {
        let mut registry = LLMRegistry::new();
        registry.register("openai", Box::new(OpenAIProvider::new()));
        Self { llm_registry: Arc::new(registry) }
    }
    
    // Test constructor with injected registry
    #[cfg(test)]
    pub fn with_registry(registry: Arc<LLMRegistry>) -> Self {
        Self { llm_registry: registry }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_with_mock() {
        let mut registry = LLMRegistry::new();
        registry.register("mock", Box::new(MockProvider::success()));
        
        let service = TestableService::with_registry(Arc::new(registry));
        assert!(service.execute("test").is_ok());
    }
}
```

---

### Registry Reset Between Tests

**For global registries:** Clear state to prevent test pollution.

```rust
pub struct GlobalRegistry {
    items: RwLock<HashMap<String, Box<dyn Provider>>>,
}

impl GlobalRegistry {
    pub fn instance() -> &'static Self {
        static INSTANCE: OnceLock<GlobalRegistry> = OnceLock::new();
        INSTANCE.get_or_init(|| GlobalRegistry {
            items: RwLock::new(HashMap::new()),
        })
    }
    
    #[cfg(test)]
    pub fn reset(&self) {
        self.items.write().unwrap().clear();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_case_1() {
        GlobalRegistry::instance().reset();
        // Test logic
    }
    
    #[test]
    fn test_case_2() {
        GlobalRegistry::instance().reset();
        // Test logic
    }
}
```

---

## 7. OCP Connection

### Open/Closed Principle

**Definition:** Software entities should be:
- **Open for extension:** Add new functionality
- **Closed for modification:** Don't change existing code

### How Registry Pattern Enables OCP

```
Without Registry (Violates OCP):
    fn execute(provider_name: &str) {
        match provider_name {
            "openai" => OpenAIProvider::execute(),
            "anthropic" => AnthropicProvider::execute(),
            // Adding new provider requires modifying this match
        }
    }

With Registry (Follows OCP):
    fn execute(provider_name: &str) {
        let provider = REGISTRY.get(provider_name)?;
        provider.execute()
    }
    
    // New provider: just register, no core modification
    REGISTRY.register("new_provider", NewProvider::new());
```

### Feature Flags with Registry

**Pattern:** Control features via configuration without code changes.

```yaml
# features.yaml
features:
  experimental_llm:
    enabled: false
    provider: local_experimental
  
  production_llm:
    enabled: true
    provider: openai
```

```rust
pub fn load_features(config: &FeatureConfig) -> LLMRegistry {
    let mut registry = LLMRegistry::new();
    
    for (name, feature) in &config.features {
        if feature.enabled {
            let provider = create_provider(&feature.provider)?;
            registry.register(name, provider);
        }
    }
    
    registry
}

// New feature: change YAML, no code deployment
```

### Plugin Architecture

**Complete OCP Example:**

```rust
// Core (closed for modification)
pub trait Plugin {
    fn name(&self) -> &str;
    fn execute(&self, input: &str) -> Result<String>;
}

#[distributed_slice]
pub static PLUGINS: [fn() -> Box<dyn Plugin>] = [..];

pub fn run_plugin(name: &str, input: &str) -> Result<String> {
    let plugin = PLUGINS.iter()
        .map(|factory| factory())
        .find(|p| p.name() == name)
        .ok_or(Error::PluginNotFound)?;
    
    plugin.execute(input)
}

// Extension (open for addition, separate crate)
#[distributed_slice(PLUGINS)]
static MARKDOWN_PLUGIN: fn() -> Box<dyn Plugin> = || {
    Box::new(MarkdownPlugin)
};

struct MarkdownPlugin;
impl Plugin for MarkdownPlugin {
    fn name(&self) -> &str { "markdown" }
    fn execute(&self, input: &str) -> Result<String> {
        Ok(markdown::render(input))
    }
}
```

**Result:** Core never modified, plugins added indefinitely.

---

## 8. Examples (Pseudocode)

### Example 1: LLM Provider Registry

```rust
// Trait definition
pub trait LLMProvider: Send + Sync {
    fn complete(&self, prompt: &str) -> Result<String>;
    fn stream(&self, prompt: &str) -> Result<Stream<String>>;
}

// Registry
pub struct LLMProviderRegistry {
    providers: RwLock<HashMap<String, Arc<dyn LLMProvider>>>,
}

impl LLMProviderRegistry {
    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<LLMProviderRegistry> = OnceLock::new();
        INSTANCE.get_or_init(|| {
            let registry = LLMProviderRegistry {
                providers: RwLock::new(HashMap::new()),
            };
            registry.init_default_providers();
            registry
        })
    }
    
    fn init_default_providers(&self) {
        self.register("openai", Arc::new(OpenAIProvider::new()));
        self.register("anthropic", Arc::new(AnthropicProvider::new()));
    }
    
    pub fn register(&self, name: &str, provider: Arc<dyn LLMProvider>) {
        self.providers.write().unwrap()
            .insert(name.to_string(), provider);
    }
    
    pub fn get(&self, name: &str) -> Result<Arc<dyn LLMProvider>> {
        self.providers.read().unwrap()
            .get(name)
            .cloned()
            .ok_or_else(|| Error::ProviderNotFound(name.to_string()))
    }
    
    pub fn list_providers(&self) -> Vec<String> {
        self.providers.read().unwrap().keys().cloned().collect()
    }
}

// Usage
async fn generate_response(provider_name: &str, prompt: &str) -> Result<String> {
    let provider = LLMProviderRegistry::global().get(provider_name)?;
    provider.complete(prompt).await
}
```

---

### Example 2: Tool Handler Registry

```rust
use linkme::distributed_slice;

// Tool trait
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn execute(&self, args: ToolArgs) -> Result<ToolOutput>;
}

// Distributed registry
#[distributed_slice]
pub static TOOL_REGISTRY: [fn() -> Box<dyn Tool>] = [..];

// Registry wrapper
pub struct ToolRegistry;

impl ToolRegistry {
    pub fn find(name: &str) -> Option<Box<dyn Tool>> {
        TOOL_REGISTRY.iter()
            .map(|factory| factory())
            .find(|tool| tool.name() == name)
    }
    
    pub fn list_all() -> Vec<ToolDescriptor> {
        TOOL_REGISTRY.iter()
            .map(|factory| {
                let tool = factory();
                ToolDescriptor {
                    name: tool.name().to_string(),
                    description: tool.description().to_string(),
                }
            })
            .collect()
    }
    
    pub fn execute(name: &str, args: ToolArgs) -> Result<ToolOutput> {
        let tool = Self::find(name)
            .ok_or_else(|| Error::ToolNotFound(name.to_string()))?;
        tool.execute(args)
    }
}

// Tool implementation (separate module)
struct GrepTool;

impl Tool for GrepTool {
    fn name(&self) -> &str { "grep" }
    fn description(&self) -> &str { "Search file contents" }
    fn execute(&self, args: ToolArgs) -> Result<ToolOutput> {
        // Implementation
    }
}

#[distributed_slice(TOOL_REGISTRY)]
static GREP_TOOL_FACTORY: fn() -> Box<dyn Tool> = || Box::new(GrepTool);

// Usage
let result = ToolRegistry::execute("grep", args)?;
```

---

### Example 3: Event Listener Registry

```rust
use std::collections::HashMap;
use std::sync::Arc;

pub type EventHandler = Arc<dyn Fn(&Event) -> Result<()> + Send + Sync>;

pub struct EventRegistry {
    listeners: RwLock<HashMap<String, Vec<EventHandler>>>,
}

impl EventRegistry {
    pub fn new() -> Self {
        Self {
            listeners: RwLock::new(HashMap::new()),
        }
    }
    
    pub fn on<F>(&self, event_name: &str, handler: F)
    where
        F: Fn(&Event) -> Result<()> + Send + Sync + 'static,
    {
        self.listeners.write().unwrap()
            .entry(event_name.to_string())
            .or_insert_with(Vec::new)
            .push(Arc::new(handler));
    }
    
    pub fn off(&self, event_name: &str) {
        self.listeners.write().unwrap().remove(event_name);
    }
    
    pub async fn dispatch(&self, event_name: &str, event: Event) -> Result<()> {
        let handlers = self.listeners.read().unwrap()
            .get(event_name)
            .cloned()
            .unwrap_or_default();
        
        for handler in handlers {
            handler(&event)?;
        }
        
        Ok(())
    }
    
    pub fn dispatch_async(&self, event_name: &str, event: Event) -> Result<()> {
        let handlers = self.listeners.read().unwrap()
            .get(event_name)
            .cloned()
            .unwrap_or_default();
        
        tokio::spawn(async move {
            for handler in handlers {
                let _ = handler(&event);
            }
        });
        
        Ok(())
    }
}

// Usage
let registry = EventRegistry::new();

registry.on("user.created", |event| {
    send_welcome_email(event.payload)?;
    Ok(())
});

registry.on("user.created", |event| {
    update_analytics(event.payload)?;
    Ok(())
});

// Trigger
registry.dispatch("user.created", Event {
    payload: user_data,
    timestamp: Utc::now(),
}).await?;
```

---

## Summary

**Registry Pattern Checklist:**

- [ ] Identify extension points (providers, plugins, handlers)
- [ ] Choose registration strategy (manual, auto-discovery, config)
- [ ] Design registry API (register, get, list, unregister)
- [ ] Apply appropriate type safety pattern
- [ ] Implement test isolation strategy
- [ ] Document registration process
- [ ] Verify OCP compliance (add without modify)

**When to Use:**
- Plugin architectures
- Multiple interchangeable implementations
- Feature flag systems
- Extensible frameworks

**When to Avoid:**
- Fixed set of implementations known at compile time (use enums)
- Performance-critical paths (consider static dispatch)
- Simple cases with 1-2 implementations (YAGNI)

**Key Insight:** Registry Pattern trades compile-time binding for runtime flexibility, enabling true Open/Closed architectures where extensions never touch core code.
