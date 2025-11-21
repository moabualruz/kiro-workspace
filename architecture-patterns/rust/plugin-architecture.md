# Plugin Architecture in Rust

## Overview

Plugin architecture enables building extensible systems where functionality can be added at runtime without modifying the core application. Rust provides multiple approaches, each with different trade-offs between flexibility, safety, and performance.

This guide covers dynamic loading with `libloading`, safety considerations, and best practices for building robust plugin systems.

## Key Concepts

### Plugin Discovery

Plugins are typically discovered by scanning a directory for shared libraries.

```rust
use std::path::Path;
use std::fs;

pub fn discover_plugins(plugin_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut plugins = Vec::new();
    
    for entry in fs::read_dir(plugin_dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.extension().map_or(false, |ext| {
            ext == "so" || ext == "dll" || ext == "dylib"
        }) {
            plugins.push(path);
        }
    }
    
    Ok(plugins)
}
```

### Plugin Loading

Dynamic loading uses `libloading` to load shared libraries at runtime.

```rust
use libloading::{Library, Symbol};

pub unsafe fn load_plugin(path: &Path) -> Result<Library> {
    Library::new(path)
        .map_err(|e| format!("Failed to load plugin: {}", e).into())
}

pub unsafe fn get_plugin_symbol<T>(
    lib: &Library,
    symbol_name: &[u8],
) -> Result<Symbol<T>> {
    lib.get(symbol_name)
        .map_err(|e| format!("Failed to get symbol: {}", e).into())
}
```

### Plugin Interface

Define a trait that all plugins must implement.

```rust
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn initialize(&mut self) -> Result<()>;
    fn execute(&self, input: &str) -> Result<String>;
    fn shutdown(&mut self) -> Result<()>;
}

// C-compatible function pointer for plugin creation
pub type PluginCreate = unsafe extern "C" fn() -> *mut dyn Plugin;
```

### Plugin Lifecycle

Plugins have a lifecycle: discovery → loading → initialization → execution → shutdown.

```rust
pub struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    pub fn new() -> Self {
        PluginManager {
            plugins: Vec::new(),
        }
    }

    pub fn load_plugin(&mut self, path: &Path) -> Result<()> {
        unsafe {
            let lib = load_plugin(path)?;
            let constructor: Symbol<PluginCreate> = lib.get(b"create_plugin")?;
            let mut plugin = Box::from_raw(constructor());
            plugin.initialize()?;
            self.plugins.push(plugin);
            std::mem::forget(lib); // Keep library loaded
        }
        Ok(())
    }

    pub fn execute_all(&self, input: &str) -> Result<Vec<String>> {
        let mut results = Vec::new();
        for plugin in &self.plugins {
            results.push(plugin.execute(input)?);
        }
        Ok(results)
    }

    pub fn shutdown(&mut self) -> Result<()> {
        for plugin in &mut self.plugins {
            plugin.shutdown()?;
        }
        Ok(())
    }
}
```

## Patterns and Examples

### Pattern 1: Basic Plugin System

A simple plugin system with dynamic loading.

```rust
use libloading::{Library, Symbol};
use std::path::Path;

pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn execute(&self, input: &str) -> Result<String>;
}

pub type PluginCreate = unsafe extern "C" fn() -> *mut dyn Plugin;

pub struct PluginManager {
    plugins: Vec<(Box<dyn Plugin>, Library)>,
}

impl PluginManager {
    pub fn new() -> Self {
        PluginManager {
            plugins: Vec::new(),
        }
    }

    pub fn load(&mut self, path: &Path) -> Result<()> {
        unsafe {
            let lib = Library::new(path)?;
            let constructor: Symbol<PluginCreate> = lib.get(b"create_plugin")?;
            let plugin = Box::from_raw(constructor());
            self.plugins.push((plugin, lib));
        }
        Ok(())
    }

    pub fn execute(&self, input: &str) -> Result<Vec<String>> {
        let mut results = Vec::new();
        for (plugin, _) in &self.plugins {
            results.push(plugin.execute(input)?);
        }
        Ok(results)
    }
}

// Usage
fn main() -> Result<()> {
    let mut manager = PluginManager::new();
    manager.load(Path::new("./plugins/my_plugin.so"))?;
    let results = manager.execute("test input")?;
    println!("Results: {:?}", results);
    Ok(())
}
```

### Pattern 2: Versioned Plugin Interface

Support multiple plugin versions for backward compatibility.

```rust
pub const PLUGIN_API_VERSION: u32 = 1;

pub trait PluginV1: Send + Sync {
    fn name(&self) -> &str;
    fn execute(&self, input: &str) -> Result<String>;
}

pub trait PluginV2: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn execute(&self, input: &str) -> Result<String>;
    fn metadata(&self) -> PluginMetadata;
}

pub enum AnyPlugin {
    V1(Box<dyn PluginV1>),
    V2(Box<dyn PluginV2>),
}

impl AnyPlugin {
    pub fn execute(&self, input: &str) -> Result<String> {
        match self {
            AnyPlugin::V1(p) => p.execute(input),
            AnyPlugin::V2(p) => p.execute(input),
        }
    }
}

pub struct PluginMetadata {
    pub name: String,
    pub version: String,
    pub author: String,
}
```

### Pattern 3: Plugin Registry

Maintain a registry of available plugins with metadata.

```rust
use std::collections::HashMap;

pub struct PluginRegistry {
    plugins: HashMap<String, PluginInfo>,
}

pub struct PluginInfo {
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub enabled: bool,
}

impl PluginRegistry {
    pub fn new() -> Self {
        PluginRegistry {
            plugins: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: String, info: PluginInfo) {
        self.plugins.insert(name, info);
    }

    pub fn list_enabled(&self) -> Vec<&PluginInfo> {
        self.plugins
            .values()
            .filter(|p| p.enabled)
            .collect()
    }

    pub fn enable(&mut self, name: &str) -> Result<()> {
        self.plugins
            .get_mut(name)
            .ok_or("Plugin not found")?
            .enabled = true;
        Ok(())
    }

    pub fn disable(&mut self, name: &str) -> Result<()> {
        self.plugins
            .get_mut(name)
            .ok_or("Plugin not found")?
            .enabled = false;
        Ok(())
    }
}
```

### Pattern 4: Plugin Isolation with Sandboxing

Use WebAssembly for safer plugin execution.

```rust
use wasmtime::{Engine, Instance, Linker, Module, Store};

pub struct WasmPluginManager {
    engine: Engine,
    store: Store<()>,
}

impl WasmPluginManager {
    pub fn new() -> Self {
        let engine = Engine::default();
        let store = Store::new(&engine, ());
        WasmPluginManager { engine, store }
    }

    pub fn load_plugin(&mut self, path: &Path) -> Result<Instance> {
        let module = Module::from_file(&self.engine, path)?;
        let mut linker = Linker::new(&self.engine);
        
        // Add host functions available to plugins
        linker.func_wrap("env", "log", |mut caller: wasmtime::Caller<'_, ()>, arg: i32| {
            println!("Plugin log: {}", arg);
        })?;

        let instance = linker.instantiate(&mut self.store, &module)?;
        Ok(instance)
    }
}

// Advantages:
// - Sandboxed execution
// - No unsafe code needed
// - Cross-platform compatibility
// - Resource limits possible
```

### Pattern 5: Plugin Communication

Enable plugins to communicate with each other and the host.

```rust
use std::sync::Arc;
use tokio::sync::RwLock;

pub trait PluginContext: Send + Sync {
    fn get_data(&self, key: &str) -> Option<String>;
    fn set_data(&self, key: String, value: String);
    fn call_plugin(&self, plugin_name: &str, method: &str, args: &str) -> Result<String>;
}

pub struct SharedContext {
    data: Arc<RwLock<HashMap<String, String>>>,
}

impl PluginContext for SharedContext {
    fn get_data(&self, key: &str) -> Option<String> {
        // Would need async context
        None
    }

    fn set_data(&self, key: String, value: String) {
        // Would need async context
    }

    fn call_plugin(&self, plugin_name: &str, method: &str, args: &str) -> Result<String> {
        // Dispatch to other plugin
        Ok(String::new())
    }
}

pub trait ContextAwarePlugin: Send + Sync {
    fn name(&self) -> &str;
    fn execute(&self, context: &dyn PluginContext, input: &str) -> Result<String>;
}
```

## Safety Considerations

### 1. Unsafe Code Isolation

Keep unsafe code minimal and well-documented.

```rust
// ✅ Unsafe code isolated and documented
/// Load a plugin from a shared library.
///
/// # Safety
///
/// This function is unsafe because:
/// - The plugin must be a valid shared library
/// - The plugin must implement the correct interface
/// - The plugin must not have conflicting global state
pub unsafe fn load_plugin(path: &Path) -> Result<Library> {
    Library::new(path)
        .map_err(|e| format!("Failed to load plugin: {}", e).into())
}
```

### 2. ABI Stability

Ensure plugin ABI is stable across versions.

```rust
// ✅ Stable ABI with explicit layout
#[repr(C)]
pub struct PluginInterface {
    pub version: u32,
    pub name: *const u8,
    pub execute: unsafe extern "C" fn(*const u8) -> *const u8,
}

// ❌ Unstable ABI (Rust layout)
pub struct PluginInterface {
    pub version: u32,
    pub name: String,
    pub execute: fn(&str) -> String,
}
```

### 3. Plugin Validation

Validate plugins before loading.

```rust
pub fn validate_plugin(path: &Path) -> Result<()> {
    // Check file exists
    if !path.exists() {
        return Err("Plugin file not found".into());
    }

    // Check file extension
    let ext = path.extension().ok_or("No file extension")?;
    if ext != "so" && ext != "dll" && ext != "dylib" {
        return Err("Invalid plugin file type".into());
    }

    // Check file permissions
    let metadata = std::fs::metadata(path)?;
    if !metadata.permissions().readonly() {
        return Err("Plugin file is writable (security risk)".into());
    }

    Ok(())
}
```

### 4. Resource Limits

Limit plugin resource usage.

```rust
pub struct PluginLimits {
    pub max_memory: usize,
    pub max_cpu_time: Duration,
    pub max_file_handles: usize,
}

pub struct LimitedPlugin {
    plugin: Box<dyn Plugin>,
    limits: PluginLimits,
    memory_used: usize,
}

impl LimitedPlugin {
    pub fn execute(&mut self, input: &str) -> Result<String> {
        // Check memory limit
        if self.memory_used > self.limits.max_memory {
            return Err("Memory limit exceeded".into());
        }

        // Execute with timeout
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.plugin.execute(input)
        }));

        match result {
            Ok(Ok(output)) => Ok(output),
            Ok(Err(e)) => Err(e),
            Err(_) => Err("Plugin panicked".into()),
        }
    }
}
```

## Best Practices

### 1. Define Clear Plugin Contracts

Make plugin interfaces explicit and well-documented.

```rust
/// Plugin interface for text processing.
///
/// All plugins must implement this trait to be loaded by the system.
///
/// # Safety
///
/// Plugins must be thread-safe (Send + Sync) and must not panic.
pub trait TextProcessor: Send + Sync {
    /// Returns the plugin name.
    fn name(&self) -> &str;

    /// Process text and return result.
    ///
    /// # Arguments
    ///
    /// * `input` - Text to process
    ///
    /// # Returns
    ///
    /// Processed text or error
    fn process(&self, input: &str) -> Result<String>;
}
```

### 2. Version Plugins Explicitly

Use semantic versioning and support multiple versions.

```rust
pub const PLUGIN_API_VERSION: u32 = 1;
pub const PLUGIN_API_MINOR: u32 = 0;

pub fn check_compatibility(plugin_version: u32) -> Result<()> {
    if plugin_version != PLUGIN_API_VERSION {
        return Err(format!(
            "Incompatible plugin version: {} (expected {})",
            plugin_version, PLUGIN_API_VERSION
        ).into());
    }
    Ok(())
}
```

### 3. Implement Plugin Lifecycle

Properly initialize and shutdown plugins.

```rust
pub trait Plugin: Send + Sync {
    fn initialize(&mut self) -> Result<()> {
        Ok(())
    }

    fn execute(&self, input: &str) -> Result<String>;

    fn shutdown(&mut self) -> Result<()> {
        Ok(())
    }
}
```

### 4. Handle Plugin Errors Gracefully

Don't let plugin errors crash the host.

```rust
pub fn execute_plugin_safely(&self, plugin: &dyn Plugin, input: &str) -> Result<String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        plugin.execute(input)
    })) {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(e)) => Err(format!("Plugin error: {}", e).into()),
        Err(_) => Err("Plugin panicked".into()),
    }
}
```

### 5. Document Security Implications

Be explicit about security considerations.

```rust
/// Load a plugin from an untrusted source.
///
/// # Security Considerations
///
/// - Plugins have full access to the host process
/// - Plugins can read/write files, network, etc.
/// - Only load plugins from trusted sources
/// - Consider using WebAssembly for untrusted plugins
/// - Validate plugin signatures if possible
pub unsafe fn load_untrusted_plugin(path: &Path) -> Result<Library> {
    // Implementation
    Library::new(path)
        .map_err(|e| format!("Failed to load plugin: {}", e).into())
}
```

## Common Pitfalls

### Pitfall 1: Ignoring ABI Stability

Don't assume Rust ABI is stable across versions.

```rust
// ❌ Unstable ABI
pub struct Plugin {
    pub name: String,
    pub version: u32,
}

// ✅ Stable ABI
#[repr(C)]
pub struct Plugin {
    pub name: *const u8,
    pub name_len: usize,
    pub version: u32,
}
```

### Pitfall 2: Unsafe Code Without Documentation

Don't use unsafe code without explaining why.

```rust
// ❌ Undocumented unsafe
unsafe {
    let plugin = lib.get::<*mut dyn Plugin>(b"create_plugin")?;
    (*plugin).initialize();
}

// ✅ Documented unsafe
// SAFETY: The plugin library must export a valid `create_plugin` function
// that returns a properly initialized Plugin instance.
unsafe {
    let plugin = lib.get::<*mut dyn Plugin>(b"create_plugin")?;
    (*plugin).initialize();
}
```

### Pitfall 3: Trusting Untrusted Plugins

Don't load plugins from untrusted sources without sandboxing.

```rust
// ❌ Dangerous
pub fn load_plugin_from_url(url: &str) -> Result<()> {
    let data = download(url)?;
    let lib = Library::new_from_bytes(&data)?;
    // Plugin has full access to host!
}

// ✅ Safe
pub fn load_plugin_from_url(url: &str) -> Result<()> {
    let data = download(url)?;
    // Verify signature
    verify_signature(&data)?;
    // Load in WebAssembly sandbox
    load_wasm_plugin(&data)?;
}
```

### Pitfall 4: Memory Leaks

Don't forget to clean up plugin resources.

```rust
// ❌ Memory leak
pub fn load_plugin(path: &Path) -> Result<Box<dyn Plugin>> {
    unsafe {
        let lib = Library::new(path)?;
        let constructor: Symbol<PluginCreate> = lib.get(b"create_plugin")?;
        let plugin = Box::from_raw(constructor());
        // lib is dropped here, but plugin still references it!
        Ok(plugin)
    }
}

// ✅ Proper cleanup
pub struct PluginHandle {
    plugin: Box<dyn Plugin>,
    _lib: Library,
}

pub fn load_plugin(path: &Path) -> Result<PluginHandle> {
    unsafe {
        let lib = Library::new(path)?;
        let constructor: Symbol<PluginCreate> = lib.get(b"create_plugin")?;
        let plugin = Box::from_raw(constructor());
        Ok(PluginHandle {
            plugin,
            _lib: lib,
        })
    }
}
```

## Related Topics

- [Trait-Based Polymorphism](./trait-based-polymorphism.md)
- [Unsafe Rust Knowledge Base](../../knowledge-base/rust/unsafe-rust/)
- [FFI and Bindings](../../knowledge-base/rust/unsafe-rust/ffi-and-bindings.md)

## Summary

Plugin architecture enables extensible systems with:

- **Dynamic Loading**: Load plugins at runtime without recompilation
- **Loose Coupling**: Plugins are independent of each other
- **Extensibility**: Add new functionality without modifying core
- **Flexibility**: Multiple implementation approaches (dynamic loading, WebAssembly)

Trade-offs:

- **Safety**: Requires careful unsafe code management
- **Complexity**: More complex than static linking
- **Performance**: Small overhead from dynamic loading
- **Compatibility**: Must maintain ABI stability

Choose plugin architecture when you need runtime extensibility and can manage the safety and complexity trade-offs.

