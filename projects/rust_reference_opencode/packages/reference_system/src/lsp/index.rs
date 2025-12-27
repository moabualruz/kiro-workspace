//! LSP module - Main Language Server Protocol integration
//!
//! Provides LSP client management, state handling, and operations like
//! hover, definition, references, diagnostics, and symbol search.
//!
//! Translated from: packages/opencode/src/lsp/index.ts

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, RwLock};
use url::Url;

use super::client::{self, lsp_client, Diagnostic, Info as ClientInfo};
use super::server::{self, LSPServerInfo, LSPServerHandle};
// use crate::bus::{Bus, BusEvent};
// use crate::config::Config;
// use crate::flag::Flag;
// use crate::project::instance::Instance;
// use crate::util::log::Log;

/// LSP namespace - main module for LSP functionality
pub mod lsp {
    use super::*;

    // const LOG: Log = Log::create("lsp");

    /// Event definitions
    pub mod event {
        pub const UPDATED: &str = "lsp.updated";
    }

    /// LSP Range schema
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Range {
        pub start: Position,
        pub end: Position,
    }

    /// LSP Position
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Position {
        pub line: u32,
        pub character: u32,
    }

    /// LSP Symbol (workspace symbol)
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Symbol {
        pub name: String,
        pub kind: i32,
        pub location: Location,
    }

    /// LSP Location
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Location {
        pub uri: String,
        pub range: Range,
    }

    /// LSP Document Symbol
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DocumentSymbol {
        pub name: String,
        #[serde(default)]
        pub detail: Option<String>,
        pub kind: i32,
        pub range: Range,
        #[serde(rename = "selectionRange")]
        pub selection_range: Range,
    }

    /// Symbol kinds enum
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[repr(i32)]
    pub enum SymbolKind {
        File = 1,
        Module = 2,
        Namespace = 3,
        Package = 4,
        Class = 5,
        Method = 6,
        Property = 7,
        Field = 8,
        Constructor = 9,
        Enum = 10,
        Interface = 11,
        Function = 12,
        Variable = 13,
        Constant = 14,
        String = 15,
        Number = 16,
        Boolean = 17,
        Array = 18,
        Object = 19,
        Key = 20,
        Null = 21,
        EnumMember = 22,
        Struct = 23,
        Event = 24,
        Operator = 25,
        TypeParameter = 26,
    }

    /// Kinds to include in workspace symbol search
    const SYMBOL_KINDS: &[SymbolKind] = &[
        SymbolKind::Class,
        SymbolKind::Function,
        SymbolKind::Method,
        SymbolKind::Interface,
        SymbolKind::Variable,
        SymbolKind::Constant,
        SymbolKind::Struct,
        SymbolKind::Enum,
    ];

    /// LSP Status for a connected server
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Status {
        pub id: String,
        pub name: String,
        pub root: String,
        pub status: StatusValue,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum StatusValue {
        Connected,
        Error,
    }

    /// LSP State - manages all LSP clients and servers
    pub struct State {
        pub broken: HashSet<String>,
        pub servers: HashMap<String, LSPServerInfo>,
        pub clients: Vec<ClientInfo>,
        pub spawning: HashMap<String, ()>, // Simplified - would be async task handles
    }

    impl State {
        pub fn new() -> Self {
            Self {
                broken: HashSet::new(),
                servers: HashMap::new(),
                clients: Vec::new(),
                spawning: HashMap::new(),
            }
        }
    }

    impl Default for State {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Global state holder
    static STATE: RwLock<Option<Arc<Mutex<State>>>> = RwLock::new(None);

    /// Filter experimental servers based on flags
    fn filter_experimental_servers(servers: &mut HashMap<String, LSPServerInfo>) {
        let experimental_ty = std::env::var("OPENCODE_EXPERIMENTAL_LSP_TY")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        if experimental_ty {
            // If experimental flag is enabled, disable pyright
            if servers.contains_key("pyright") {
                // log.info("LSP server pyright is disabled because OPENCODE_EXPERIMENTAL_LSP_TY is enabled")
                servers.remove("pyright");
            }
        } else {
            // If experimental flag is disabled, disable ty
            servers.remove("ty");
        }
    }

    /// Initialize LSP state
    pub async fn init() -> Result<Arc<Mutex<State>>, Box<dyn Error + Send + Sync>> {
        // Check if already initialized
        {
            let state_guard = STATE.read().map_err(|e| format!("Lock error: {}", e))?;
            if let Some(ref state) = *state_guard {
                return Ok(state.clone());
            }
        }

        let mut state = State::new();

        // Check config for LSP settings
        // let cfg = Config::get().await?;
        // if cfg.lsp == false {
        //     log.info("all LSPs are disabled");
        //     return state;
        // }

        // Load all built-in LSP servers
        for (id, server) in server::get_all_servers() {
            state.servers.insert(id.to_string(), server);
        }

        filter_experimental_servers(&mut state.servers);

        // Apply config overrides would go here
        // for (name, item) in cfg.lsp.entries() { ... }

        // log.info("enabled LSP servers", { serverIds: ... });

        let state = Arc::new(Mutex::new(state));
        
        // Store in global
        {
            let mut state_guard = STATE.write().map_err(|e| format!("Lock error: {}", e))?;
            *state_guard = Some(state.clone());
        }

        Ok(state)
    }

    /// Get current state (initializes if needed)
    async fn get_state() -> Result<Arc<Mutex<State>>, Box<dyn Error + Send + Sync>> {
        init().await
    }

    /// Get LSP server status
    pub async fn status() -> Result<Vec<Status>, Box<dyn Error + Send + Sync>> {
        let state = get_state().await?;
        let state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        let mut result = Vec::new();
        for client in &state_guard.clients {
            if let Some(server) = state_guard.servers.get(&client.server_id) {
                result.push(Status {
                    id: client.server_id.clone(),
                    name: server.id.clone(),
                    root: client.root.clone(), // Would use path::relative(Instance::directory, client.root)
                    status: StatusValue::Connected,
                });
            }
        }
        Ok(result)
    }

    /// Get clients for a specific file
    async fn get_clients(file: &str) -> Result<Vec<usize>, Box<dyn Error + Send + Sync>> {
        let state = get_state().await?;
        let extension = Path::new(file)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e))
            .unwrap_or_else(|| file.to_string());

        let mut result = Vec::new();
        let mut state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;

        let server_ids: Vec<String> = state_guard.servers.keys().cloned().collect();
        
        for server_id in server_ids {
            let server = state_guard.servers.get(&server_id).cloned();
            if let Some(server) = server {
                // Check extension match
                if !server.extensions.is_empty() && !server.extensions.contains(&extension) {
                    continue;
                }

                // Get root for this file
                let root = match (server.root)(file).await {
                    Some(r) => r,
                    None => continue,
                };

                let key = format!("{}{}", root, server_id);
                if state_guard.broken.contains(&key) {
                    continue;
                }

                // Check for existing client
                let existing_idx = state_guard.clients.iter().position(|c| {
                    c.root == root && c.server_id == server_id
                });

                if let Some(idx) = existing_idx {
                    result.push(idx);
                    continue;
                }

                // Check for inflight spawn
                if state_guard.spawning.contains_key(&key) {
                    // Would wait for inflight task
                    continue;
                }

                // Spawn new client
                state_guard.spawning.insert(key.clone(), ());
                
                // Schedule spawn (simplified - would be async)
                let spawn_result = schedule_spawn(&server, &root, &key).await;
                
                state_guard.spawning.remove(&key);

                match spawn_result {
                    Ok(client) => {
                        state_guard.clients.push(client);
                        let idx = state_guard.clients.len() - 1;
                        result.push(idx);
                        // Bus.publish(Event.Updated, {})
                    }
                    Err(_) => {
                        state_guard.broken.insert(key);
                    }
                }
            }
        }

        Ok(result)
    }

    /// Schedule spawning an LSP server and client
    async fn schedule_spawn(
        server: &LSPServerInfo,
        root: &str,
        key: &str,
    ) -> Result<ClientInfo, Box<dyn Error + Send + Sync>> {
        let handle = (server.spawn)(root).await?;
        
        if handle.is_none() {
            return Err("Failed to spawn LSP server".into());
        }
        let handle = handle.unwrap();

        // log.info("spawned lsp server", { serverID: server.id })

        let client = lsp_client::create(lsp_client::CreateInput {
            server_id: server.id.clone(),
            server: handle,
            root: root.to_string(),
        }).await?;

        Ok(client)
    }

    /// Check if there are available LSP clients for a file
    pub async fn has_clients(file: &str) -> Result<bool, Box<dyn Error + Send + Sync>> {
        let state = get_state().await?;
        let state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        let extension = Path::new(file)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e))
            .unwrap_or_else(|| file.to_string());

        for server in state_guard.servers.values() {
            if !server.extensions.is_empty() && !server.extensions.contains(&extension) {
                continue;
            }
            
            let root = match (server.root)(file).await {
                Some(r) => r,
                None => continue,
            };

            let key = format!("{}{}", root, server.id);
            if state_guard.broken.contains(&key) {
                continue;
            }

            return Ok(true);
        }

        Ok(false)
    }

    /// Touch a file (open or update it in LSP servers)
    pub async fn touch_file(input: &str, wait_for_diagnostics: bool) -> Result<(), Box<dyn Error + Send + Sync>> {
        // log.info("touching file", { file: input })
        let client_indices = get_clients(input).await?;
        let state = get_state().await?;
        
        for idx in client_indices {
            let mut state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
            if idx < state_guard.clients.len() {
                let client = &mut state_guard.clients[idx];
                
                if wait_for_diagnostics {
                    let _ = client.wait_for_diagnostics(input).await;
                }
                
                let _ = client.notify.open(input).await;
            }
        }

        Ok(())
    }

    /// Get all diagnostics from all clients
    pub async fn diagnostics() -> Result<HashMap<String, Vec<Diagnostic>>, Box<dyn Error + Send + Sync>> {
        let state = get_state().await?;
        let state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        let mut results: HashMap<String, Vec<Diagnostic>> = HashMap::new();
        
        for client in &state_guard.clients {
            if let Ok(client_diags) = client.get_diagnostics() {
                for (path, diags) in client_diags {
                    results.entry(path).or_default().extend(diags);
                }
            }
        }

        Ok(results)
    }

    /// Input for position-based LSP requests
    #[derive(Debug, Clone)]
    pub struct PositionInput {
        pub file: String,
        pub line: u32,
        pub character: u32,
    }

    /// Get hover information at a position
    pub async fn hover(input: PositionInput) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        run(&input.file, |client| {
            let uri = path_to_file_url(&input.file)?;
            let result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/hover", json!({
                    "textDocument": { "uri": uri },
                    "position": {
                        "line": input.line,
                        "character": input.character
                    }
                })).await
            });
            Ok(result.unwrap_or(Value::Null))
        }).await
    }

    /// Search for workspace symbols
    pub async fn workspace_symbol(query: &str) -> Result<Vec<Symbol>, Box<dyn Error + Send + Sync>> {
        let results = run_all(|client| {
            let result = futures::executor::block_on(async {
                client.connection.send_request("workspace/symbol", json!({
                    "query": query
                })).await
            });
            
            match result {
                Ok(Value::Array(arr)) => {
                    let symbols: Vec<Symbol> = arr.into_iter()
                        .filter_map(|v| serde_json::from_value(v).ok())
                        .filter(|s: &Symbol| {
                            SYMBOL_KINDS.iter().any(|k| *k as i32 == s.kind)
                        })
                        .take(10)
                        .collect();
                    Ok(symbols)
                }
                _ => Ok(vec![])
            }
        }).await?;

        Ok(results.into_iter().flatten().collect())
    }

    /// Get document symbols
    pub async fn document_symbol(uri: &str) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        let file = Url::parse(uri)?
            .to_file_path()
            .map_err(|_| "Invalid file URL")?
            .to_string_lossy()
            .to_string();

        let results = run(&file, |client| {
            let result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/documentSymbol", json!({
                    "textDocument": { "uri": uri }
                })).await
            });
            Ok(result.unwrap_or(Value::Array(vec![])))
        }).await?;

        Ok(results.into_iter()
            .filter_map(|v| match v {
                Value::Array(arr) => Some(arr),
                _ => None,
            })
            .flatten()
            .filter(|v| !v.is_null())
            .collect())
    }

    /// Go to definition
    pub async fn definition(input: PositionInput) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        let results = run(&input.file, |client| {
            let uri = path_to_file_url(&input.file)?;
            let result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/definition", json!({
                    "textDocument": { "uri": uri },
                    "position": {
                        "line": input.line,
                        "character": input.character
                    }
                })).await
            });
            Ok(result.unwrap_or(Value::Null))
        }).await?;

        Ok(flatten_and_filter(results))
    }

    /// Find references
    pub async fn references(input: PositionInput) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        let results = run(&input.file, |client| {
            let uri = path_to_file_url(&input.file)?;
            let result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/references", json!({
                    "textDocument": { "uri": uri },
                    "position": {
                        "line": input.line,
                        "character": input.character
                    },
                    "context": { "includeDeclaration": true }
                })).await
            });
            Ok(result.unwrap_or(Value::Array(vec![])))
        }).await?;

        Ok(flatten_and_filter(results))
    }

    /// Find implementations
    pub async fn implementation(input: PositionInput) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        let results = run(&input.file, |client| {
            let uri = path_to_file_url(&input.file)?;
            let result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/implementation", json!({
                    "textDocument": { "uri": uri },
                    "position": {
                        "line": input.line,
                        "character": input.character
                    }
                })).await
            });
            Ok(result.unwrap_or(Value::Null))
        }).await?;

        Ok(flatten_and_filter(results))
    }

    /// Prepare call hierarchy
    pub async fn prepare_call_hierarchy(input: PositionInput) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        let results = run(&input.file, |client| {
            let uri = path_to_file_url(&input.file)?;
            let result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/prepareCallHierarchy", json!({
                    "textDocument": { "uri": uri },
                    "position": {
                        "line": input.line,
                        "character": input.character
                    }
                })).await
            });
            Ok(result.unwrap_or(Value::Array(vec![])))
        }).await?;

        Ok(flatten_and_filter(results))
    }

    /// Get incoming calls
    pub async fn incoming_calls(input: PositionInput) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        let results = run(&input.file, |client| {
            let uri = path_to_file_url(&input.file)?;
            
            // First prepare call hierarchy
            let items_result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/prepareCallHierarchy", json!({
                    "textDocument": { "uri": uri },
                    "position": {
                        "line": input.line,
                        "character": input.character
                    }
                })).await
            });

            let items = match items_result {
                Ok(Value::Array(arr)) if !arr.is_empty() => arr,
                _ => return Ok(Value::Array(vec![])),
            };

            // Get incoming calls for first item
            let result = futures::executor::block_on(async {
                client.connection.send_request("callHierarchy/incomingCalls", json!({
                    "item": items[0]
                })).await
            });

            Ok(result.unwrap_or(Value::Array(vec![])))
        }).await?;

        Ok(flatten_and_filter(results))
    }

    /// Get outgoing calls
    pub async fn outgoing_calls(input: PositionInput) -> Result<Vec<Value>, Box<dyn Error + Send + Sync>> {
        let results = run(&input.file, |client| {
            let uri = path_to_file_url(&input.file)?;
            
            // First prepare call hierarchy
            let items_result = futures::executor::block_on(async {
                client.connection.send_request("textDocument/prepareCallHierarchy", json!({
                    "textDocument": { "uri": uri },
                    "position": {
                        "line": input.line,
                        "character": input.character
                    }
                })).await
            });

            let items = match items_result {
                Ok(Value::Array(arr)) if !arr.is_empty() => arr,
                _ => return Ok(Value::Array(vec![])),
            };

            // Get outgoing calls for first item
            let result = futures::executor::block_on(async {
                client.connection.send_request("callHierarchy/outgoingCalls", json!({
                    "item": items[0]
                })).await
            });

            Ok(result.unwrap_or(Value::Array(vec![])))
        }).await?;

        Ok(flatten_and_filter(results))
    }

    /// Run a function on all clients
    async fn run_all<T, F>(f: F) -> Result<Vec<T>, Box<dyn Error + Send + Sync>>
    where
        F: Fn(&ClientInfo) -> Result<T, Box<dyn Error + Send + Sync>>,
    {
        let state = get_state().await?;
        let state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        let mut results = Vec::new();
        for client in &state_guard.clients {
            if let Ok(result) = f(client) {
                results.push(result);
            }
        }
        Ok(results)
    }

    /// Run a function on clients for a specific file
    async fn run<T, F>(file: &str, f: F) -> Result<Vec<T>, Box<dyn Error + Send + Sync>>
    where
        F: Fn(&ClientInfo) -> Result<T, Box<dyn Error + Send + Sync>>,
    {
        let client_indices = get_clients(file).await?;
        let state = get_state().await?;
        let state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
        
        let mut results = Vec::new();
        for idx in client_indices {
            if idx < state_guard.clients.len() {
                if let Ok(result) = f(&state_guard.clients[idx]) {
                    results.push(result);
                }
            }
        }
        Ok(results)
    }

    /// Convert path to file:// URL
    fn path_to_file_url(path: &str) -> Result<String, Box<dyn Error + Send + Sync>> {
        let url = Url::from_file_path(path)
            .map_err(|_| format!("Invalid path: {}", path))?;
        Ok(url.to_string())
    }

    /// Flatten results and filter out nulls
    fn flatten_and_filter(results: Vec<Value>) -> Vec<Value> {
        results.into_iter()
            .flat_map(|v| match v {
                Value::Array(arr) => arr,
                other if !other.is_null() => vec![other],
                _ => vec![],
            })
            .filter(|v| !v.is_null())
            .collect()
    }

    /// Diagnostic formatting utilities
    pub mod diagnostic {
        use super::*;

        /// Format a diagnostic in a human-readable way
        pub fn pretty(diagnostic: &Diagnostic) -> String {
            let severity_map: HashMap<i32, &str> = [
                (1, "ERROR"),
                (2, "WARN"),
                (3, "INFO"),
                (4, "HINT"),
            ].into_iter().collect();

            let severity = diagnostic.severity
                .and_then(|s| severity_map.get(&s).copied())
                .unwrap_or("ERROR");
            
            let line = diagnostic.range.start.line + 1;
            let col = diagnostic.range.start.character + 1;

            format!("{} [{}:{}] {}", severity, line, col, diagnostic.message)
        }
    }
}

// Re-export main types and functions
pub use lsp::*;
