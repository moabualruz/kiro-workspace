//! LSP Client module - JSON-RPC connection management for LSP servers
//!
//! Translated from: packages/opencode/src/lsp/client.ts

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;
use url::Url;

use super::language::LANGUAGE_EXTENSIONS;
use super::server::LSPServerHandle;
// use crate::bus::{Bus, BusEvent};
// use crate::project::instance::Instance;
// use crate::util::filesystem::Filesystem;
// use crate::util::log::Log;

const DIAGNOSTICS_DEBOUNCE_MS: u64 = 150;

/// LSP Client namespace
pub mod lsp_client {
    use super::*;

    // const LOG: Log = Log::create("lsp.client");

    /// LSP Diagnostic from server
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Diagnostic {
        pub range: DiagnosticRange,
        pub message: String,
        #[serde(default)]
        pub severity: Option<i32>,
        #[serde(default)]
        pub code: Option<Value>,
        #[serde(default)]
        pub source: Option<String>,
        #[serde(rename = "relatedInformation", default)]
        pub related_information: Option<Vec<DiagnosticRelatedInformation>>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DiagnosticRange {
        pub start: Position,
        pub end: Position,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Position {
        pub line: u32,
        pub character: u32,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DiagnosticRelatedInformation {
        pub location: Location,
        pub message: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Location {
        pub uri: String,
        pub range: DiagnosticRange,
    }

    /// LSP Initialize Error
    #[derive(Debug)]
    pub struct InitializeError {
        pub server_id: String,
        pub cause: Option<Box<dyn Error + Send + Sync>>,
    }

    impl std::fmt::Display for InitializeError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "LSPInitializeError: server_id={}", self.server_id)
        }
    }

    impl Error for InitializeError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.cause.as_ref().map(|e| e.as_ref() as &(dyn Error + 'static))
        }
    }

    /// Diagnostics event payload
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DiagnosticsEvent {
        pub server_id: String,
        pub path: String,
    }

    /// Event definitions
    pub mod event {
        use super::*;

        pub const DIAGNOSTICS: &str = "lsp.client.diagnostics";

        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct DiagnosticsPayload {
            pub server_id: String,
            pub path: String,
        }
    }

    /// JSON-RPC Message types
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct JsonRpcRequest {
        pub jsonrpc: String,
        pub id: i64,
        pub method: String,
        #[serde(default)]
        pub params: Option<Value>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct JsonRpcResponse {
        pub jsonrpc: String,
        pub id: Option<i64>,
        #[serde(default)]
        pub result: Option<Value>,
        #[serde(default)]
        pub error: Option<JsonRpcError>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct JsonRpcNotification {
        pub jsonrpc: String,
        pub method: String,
        #[serde(default)]
        pub params: Option<Value>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct JsonRpcError {
        pub code: i64,
        pub message: String,
        #[serde(default)]
        pub data: Option<Value>,
    }

    /// LSP Connection wrapper for JSON-RPC communication
    pub struct Connection {
        stdin: Arc<Mutex<ChildStdin>>,
        stdout: Arc<Mutex<BufReader<ChildStdout>>>,
        request_id: Arc<Mutex<i64>>,
        pending_requests: Arc<Mutex<HashMap<i64, tokio::sync::oneshot::Sender<Value>>>>,
    }

    impl Connection {
        pub fn new(stdin: ChildStdin, stdout: ChildStdout) -> Self {
            Self {
                stdin: Arc::new(Mutex::new(stdin)),
                stdout: Arc::new(Mutex::new(BufReader::new(stdout))),
                request_id: Arc::new(Mutex::new(0)),
                pending_requests: Arc::new(Mutex::new(HashMap::new())),
            }
        }

        /// Send a JSON-RPC request and wait for response
        pub async fn send_request(&self, method: &str, params: Value) -> Result<Value, Box<dyn Error + Send + Sync>> {
            let id = {
                let mut id_guard = self.request_id.lock().map_err(|e| format!("Lock error: {}", e))?;
                *id_guard += 1;
                *id_guard
            };

            let request = JsonRpcRequest {
                jsonrpc: "2.0".to_string(),
                id,
                method: method.to_string(),
                params: Some(params),
            };

            let request_json = serde_json::to_string(&request)?;
            let message = format!("Content-Length: {}\r\n\r\n{}", request_json.len(), request_json);

            {
                let mut stdin = self.stdin.lock().map_err(|e| format!("Lock error: {}", e))?;
                stdin.write_all(message.as_bytes())?;
                stdin.flush()?;
            }

            // Read response (simplified - in production would use async I/O)
            let response = self.read_response()?;
            
            if let Some(error) = response.error {
                return Err(format!("LSP error {}: {}", error.code, error.message).into());
            }

            Ok(response.result.unwrap_or(Value::Null))
        }

        /// Send a JSON-RPC notification (no response expected)
        pub fn send_notification(&self, method: &str, params: Value) -> Result<(), Box<dyn Error + Send + Sync>> {
            let notification = JsonRpcNotification {
                jsonrpc: "2.0".to_string(),
                method: method.to_string(),
                params: Some(params),
            };

            let notification_json = serde_json::to_string(&notification)?;
            let message = format!("Content-Length: {}\r\n\r\n{}", notification_json.len(), notification_json);

            let mut stdin = self.stdin.lock().map_err(|e| format!("Lock error: {}", e))?;
            stdin.write_all(message.as_bytes())?;
            stdin.flush()?;

            Ok(())
        }

        /// Read a JSON-RPC response from stdout
        fn read_response(&self) -> Result<JsonRpcResponse, Box<dyn Error + Send + Sync>> {
            let mut stdout = self.stdout.lock().map_err(|e| format!("Lock error: {}", e))?;
            
            // Read headers
            let mut headers = String::new();
            let mut content_length: usize = 0;
            
            loop {
                let mut line = String::new();
                stdout.read_line(&mut line)?;
                
                if line == "\r\n" || line == "\n" {
                    break;
                }
                
                if line.to_lowercase().starts_with("content-length:") {
                    let len_str = line.split(':').nth(1).unwrap_or("0").trim();
                    content_length = len_str.parse().unwrap_or(0);
                }
                
                headers.push_str(&line);
            }

            // Read content
            let mut content = vec![0u8; content_length];
            stdout.get_mut().read_exact(&mut content)?;
            
            let response: JsonRpcResponse = serde_json::from_slice(&content)?;
            Ok(response)
        }

        /// End the connection
        pub fn end(&self) {
            // Connection cleanup
        }

        /// Dispose resources
        pub fn dispose(&self) {
            // Resource disposal
        }
    }

    /// Notification handlers for the client
    pub struct NotifyHandler {
        connection: Arc<Connection>,
        files: Arc<Mutex<HashMap<String, i32>>>,
        diagnostics: Arc<Mutex<HashMap<String, Vec<Diagnostic>>>>,
        // instance_directory: String,
    }

    impl NotifyHandler {
        /// Open or update a file in the LSP server
        pub async fn open(&self, path: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
            let abs_path = if Path::new(path).is_absolute() {
                PathBuf::from(path)
            } else {
                // path::resolve(Instance::directory, path)
                PathBuf::from(path)
            };

            let text = std::fs::read_to_string(&abs_path)?;
            let extension = abs_path.extension()
                .and_then(|e| e.to_str())
                .map(|e| format!(".{}", e))
                .unwrap_or_default();
            let language_id = LANGUAGE_EXTENSIONS.get(extension.as_str())
                .copied()
                .unwrap_or("plaintext");

            let path_str = abs_path.to_string_lossy().to_string();
            let uri = path_to_file_url(&abs_path)?;

            let mut files = self.files.lock().map_err(|e| format!("Lock error: {}", e))?;
            
            if let Some(version) = files.get(&path_str).copied() {
                // File already open - send didChange
                let next = version + 1;
                files.insert(path_str.clone(), next);
                drop(files);

                // log.info("textDocument/didChange", { path, version: next })
                self.connection.send_notification("textDocument/didChange", json!({
                    "textDocument": {
                        "uri": uri,
                        "version": next
                    },
                    "contentChanges": [{ "text": text }]
                }))?;
            } else {
                // New file - send didOpen
                files.insert(path_str.clone(), 0);
                drop(files);

                // Remove from diagnostics cache
                let mut diags = self.diagnostics.lock().map_err(|e| format!("Lock error: {}", e))?;
                diags.remove(&path_str);
                drop(diags);

                // log.info("textDocument/didOpen", { path })
                self.connection.send_notification("textDocument/didOpen", json!({
                    "textDocument": {
                        "uri": uri,
                        "languageId": language_id,
                        "version": 0,
                        "text": text
                    }
                }))?;
            }

            Ok(())
        }
    }

    /// LSP Client Info - the main client handle
    pub struct Info {
        pub root: String,
        pub server_id: String,
        pub connection: Arc<Connection>,
        pub notify: NotifyHandler,
        pub diagnostics: Arc<Mutex<HashMap<String, Vec<Diagnostic>>>>,
        process: Child,
    }

    impl Info {
        /// Get current diagnostics map
        pub fn get_diagnostics(&self) -> Result<HashMap<String, Vec<Diagnostic>>, Box<dyn Error + Send + Sync>> {
            let diags = self.diagnostics.lock().map_err(|e| format!("Lock error: {}", e))?;
            Ok(diags.clone())
        }

        /// Wait for diagnostics on a specific file
        pub async fn wait_for_diagnostics(&self, path: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
            let normalized_path = if Path::new(path).is_absolute() {
                PathBuf::from(path)
            } else {
                // Filesystem::normalize_path(path::resolve(Instance::directory, path))
                PathBuf::from(path)
            };
            let path_str = normalized_path.to_string_lossy().to_string();

            // log.info("waiting for diagnostics", { path: normalized_path })

            // Wait with timeout and debounce
            let result = timeout(Duration::from_millis(3000), async {
                // In a real implementation, this would subscribe to Bus events
                // and wait for diagnostics with debouncing
                tokio::time::sleep(Duration::from_millis(DIAGNOSTICS_DEBOUNCE_MS)).await;
                // log.info("got diagnostics", { path: normalized_path })
            }).await;

            // Ignore timeout errors
            let _ = result;
            Ok(())
        }

        /// Shutdown the LSP client
        pub async fn shutdown(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
            // l.info("shutting down")
            self.connection.end();
            self.connection.dispose();
            self.process.kill()?;
            // l.info("shutdown")
            Ok(())
        }
    }

    /// Create input parameters
    pub struct CreateInput {
        pub server_id: String,
        pub server: LSPServerHandle,
        pub root: String,
    }

    /// Create a new LSP client
    pub async fn create(input: CreateInput) -> Result<Info, Box<dyn Error + Send + Sync>> {
        // let l = LOG.clone().tag("serverID", &input.server_id);
        // l.info("starting client");

        let mut process = input.server.process;
        let stdin = process.stdin.take()
            .ok_or("Failed to get stdin from LSP process")?;
        let stdout = process.stdout.take()
            .ok_or("Failed to get stdout from LSP process")?;

        let connection = Arc::new(Connection::new(stdin, stdout));
        let diagnostics: Arc<Mutex<HashMap<String, Vec<Diagnostic>>>> = Arc::new(Mutex::new(HashMap::new()));
        let files: Arc<Mutex<HashMap<String, i32>>> = Arc::new(Mutex::new(HashMap::new()));

        // Set up notification handlers would be done here
        // connection.on_notification("textDocument/publishDiagnostics", ...)
        // connection.on_request("window/workDoneProgress/create", ...)
        // connection.on_request("workspace/configuration", ...)
        // connection.on_request("client/registerCapability", ...)
        // connection.on_request("client/unregisterCapability", ...)
        // connection.on_request("workspace/workspaceFolders", ...)

        // connection.listen() would start the message loop

        // l.info("sending initialize")
        let root_uri = path_to_file_url(Path::new(&input.root))?;
        let pid = process.id();

        let init_result = timeout(Duration::from_millis(45000), async {
            connection.send_request("initialize", json!({
                "rootUri": root_uri,
                "processId": pid,
                "workspaceFolders": [{
                    "name": "workspace",
                    "uri": root_uri
                }],
                "initializationOptions": input.server.initialization.clone().unwrap_or(json!({})),
                "capabilities": {
                    "window": {
                        "workDoneProgress": true
                    },
                    "workspace": {
                        "configuration": true
                    },
                    "textDocument": {
                        "synchronization": {
                            "didOpen": true,
                            "didChange": true
                        },
                        "publishDiagnostics": {
                            "versionSupport": true
                        }
                    }
                }
            })).await
        }).await;

        match init_result {
            Ok(Ok(_)) => {},
            Ok(Err(e)) => {
                // l.error("initialize error", { error: e })
                return Err(Box::new(InitializeError {
                    server_id: input.server_id,
                    cause: Some(e),
                }));
            },
            Err(_) => {
                // Timeout
                return Err(Box::new(InitializeError {
                    server_id: input.server_id,
                    cause: Some("Initialize timeout".into()),
                }));
            }
        }

        // Send initialized notification
        connection.send_notification("initialized", json!({}))?;

        // Send workspace configuration if initialization options provided
        if let Some(init_opts) = &input.server.initialization {
            connection.send_notification("workspace/didChangeConfiguration", json!({
                "settings": init_opts
            }))?;
        }

        let notify = NotifyHandler {
            connection: connection.clone(),
            files,
            diagnostics: diagnostics.clone(),
            // instance_directory: Instance::directory.to_string(),
        };

        // l.info("initialized")

        Ok(Info {
            root: input.root,
            server_id: input.server_id,
            connection,
            notify,
            diagnostics,
            process,
        })
    }

    /// Convert a path to a file:// URL
    fn path_to_file_url(path: &Path) -> Result<String, Box<dyn Error + Send + Sync>> {
        let url = Url::from_file_path(path)
            .map_err(|_| format!("Invalid path: {:?}", path))?;
        Ok(url.to_string())
    }

    /// Convert a file:// URL to a path
    #[allow(dead_code)]
    fn file_url_to_path(url: &str) -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
        let parsed = Url::parse(url)?;
        parsed.to_file_path()
            .map_err(|_| format!("Invalid file URL: {}", url).into())
    }
}

// Re-export main types
pub use lsp_client::*;
