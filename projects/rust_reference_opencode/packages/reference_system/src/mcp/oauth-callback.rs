//! MCP OAuth Callback module - HTTP server for OAuth authentication callbacks
//!
//! Translated from: packages/opencode/src/mcp/oauth-callback.ts

use std::collections::HashMap;
use std::error::Error;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;
use tokio::time::timeout;

// use crate::util::log::Log;

const OAUTH_CALLBACK_PORT: u16 = 19876;
const OAUTH_CALLBACK_PATH: &str = "/mcp/oauth/callback";

const HTML_SUCCESS: &str = r#"<!DOCTYPE html>
<html>
<head>
  <title>OpenCode - Authorization Successful</title>
  <style>
    body { font-family: system-ui, -apple-system, sans-serif; display: flex; justify-content: center; align-items: center; height: 100vh; margin: 0; background: #1a1a2e; color: #eee; }
    .container { text-align: center; padding: 2rem; }
    h1 { color: #4ade80; margin-bottom: 1rem; }
    p { color: #aaa; }
  </style>
</head>
<body>
  <div class="container">
    <h1>Authorization Successful</h1>
    <p>You can close this window and return to OpenCode.</p>
  </div>
  <script>setTimeout(() => window.close(), 2000);</script>
</body>
</html>"#;

fn html_error(error: &str) -> String {
    format!(r#"<!DOCTYPE html>
<html>
<head>
  <title>OpenCode - Authorization Failed</title>
  <style>
    body {{ font-family: system-ui, -apple-system, sans-serif; display: flex; justify-content: center; align-items: center; height: 100vh; margin: 0; background: #1a1a2e; color: #eee; }}
    .container {{ text-align: center; padding: 2rem; }}
    h1 {{ color: #f87171; margin-bottom: 1rem; }}
    p {{ color: #aaa; }}
    .error {{ color: #fca5a5; font-family: monospace; margin-top: 1rem; padding: 1rem; background: rgba(248,113,113,0.1); border-radius: 0.5rem; }}
  </style>
</head>
<body>
  <div class="container">
    <h1>Authorization Failed</h1>
    <p>An error occurred during authorization.</p>
    <div class="error">{}</div>
  </div>
</body>
</html>"#, error)
}

#[derive(Debug)]
struct PendingAuth {
    resolve: oneshot::Sender<String>,
    reject: oneshot::Sender<Box<dyn Error + Send + Sync>>,
    timeout: tokio::time::Instant,
}

/// MCP OAuth Callback namespace
pub mod mcp_oauth_callback {
    use super::*;
    use tokio::net::TcpListener;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    // const LOG: Log = Log::create("mcp.oauth-callback");

    static SERVER: Mutex<Option<Arc<Mutex<ServerState>>>> = Mutex::new(None);
    static PENDING_AUTHS: Mutex<HashMap<String, PendingAuth>> = Mutex::new(HashMap::new());

    const CALLBACK_TIMEOUT_MS: u64 = 5 * 60 * 1000; // 5 minutes

    #[derive(Debug)]
    struct ServerState {
        listener: TcpListener,
        running: bool,
    }

    /// Ensure the OAuth callback server is running
    pub async fn ensure_running() -> Result<(), Box<dyn Error + Send + Sync>> {
        {
            let server_guard = SERVER.lock().map_err(|e| format!("Lock error: {}", e))?;
            if server_guard.is_some() {
                return Ok(());
            }
        }

        let running = is_port_in_use().await?;
        if running {
            // log.info("oauth callback server already running on another instance", { port: OAUTH_CALLBACK_PORT });
            return Ok(());
        }

        let listener = TcpListener::bind(format!("127.0.0.1:{}", OAUTH_CALLBACK_PORT)).await?;
        let state = Arc::new(Mutex::new(ServerState {
            listener,
            running: true,
        }));

        {
            let mut server_guard = SERVER.lock().map_err(|e| format!("Lock error: {}", e))?;
            *server_guard = Some(state.clone());
        }

        // Spawn server task
        tokio::spawn(async move {
            if let Err(e) = run_server(state).await {
                eprintln!("OAuth callback server error: {}", e);
            }
        });

        // log.info("oauth callback server started", { port: OAUTH_CALLBACK_PORT });
        Ok(())
    }

    /// Run the HTTP server
    async fn run_server(state: Arc<Mutex<ServerState>>) -> Result<(), Box<dyn Error + Send + Sync>> {
        loop {
            let (mut socket, _) = {
                let state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
                if !state_guard.running {
                    break;
                }
                state_guard.listener.accept().await?
            };

            tokio::spawn(async move {
                if let Err(e) = handle_connection(socket).await {
                    eprintln!("Connection handling error: {}", e);
                }
            });
        }
        Ok(())
    }

    /// Handle an incoming HTTP connection
    async fn handle_connection(mut socket: tokio::net::TcpStream) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut buffer = [0; 1024];
        let n = socket.read(&mut buffer).await?;
        let request = String::from_utf8_lossy(&buffer[..n]);

        // Parse the request line
        let first_line = request.lines().next().unwrap_or("");
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() < 2 {
            return Ok(());
        }

        let method = parts[0];
        let path_query = parts[1];

        if method != "GET" {
            let response = "HTTP/1.1 405 Method Not Allowed\r\n\r\n";
            socket.write_all(response.as_bytes()).await?;
            return Ok(());
        }

        // Parse URL
        let url = if let Some(query_pos) = path_query.find('?') {
            let path = &path_query[..query_pos];
            let query = &path_query[query_pos + 1..];

            if path != OAUTH_CALLBACK_PATH {
                let response = "HTTP/1.1 404 Not Found\r\n\r\n";
                socket.write_all(response.as_bytes()).await?;
                return Ok(());
            }

            // Parse query parameters
            let params: HashMap<String, String> = query
                .split('&')
                .filter_map(|pair| {
                    let mut parts = pair.split('=');
                    let key = parts.next()?.to_string();
                    let value = parts.next().unwrap_or("").to_string();
                    Some((key, value))
                })
                .collect();

            params
        } else {
            HashMap::new()
        };

        let code = url.get("code");
        let state = url.get("state");
        let error = url.get("error");
        let error_description = url.get("error_description");

        // log.info("received oauth callback", { hasCode: !!code, state, error });

        // Enforce state parameter presence
        if state.is_none() {
            let error_msg = "Missing required state parameter - potential CSRF attack";
            // log.error("oauth callback missing state parameter", { url: path_query });
            let response = format!(
                "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\n\r\n{}",
                html_error(error_msg)
            );
            socket.write_all(response.as_bytes()).await?;
            return Ok(());
        }

        let state = state.unwrap();

        if let Some(error) = error {
            let error_msg = error_description.as_ref().unwrap_or(error);
            {
                let mut pending_guard = PENDING_AUTHS.lock().map_err(|e| format!("Lock error: {}", e))?;
                if let Some(pending) = pending_guard.remove(state) {
                    let _ = pending.reject.send(error_msg.clone().into());
                }
            }
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n{}",
                html_error(error_msg)
            );
            socket.write_all(response.as_bytes()).await?;
            return Ok(());
        }

        if code.is_none() {
            let response = format!(
                "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\n\r\n{}",
                html_error("No authorization code provided")
            );
            socket.write_all(response.as_bytes()).await?;
            return Ok(());
        }

        let code = code.unwrap();

        // Validate state parameter
        let pending = {
            let mut pending_guard = PENDING_AUTHS.lock().map_err(|e| format!("Lock error: {}", e))?;
            pending_guard.remove(state)
        };

        if pending.is_none() {
            let error_msg = "Invalid or expired state parameter - potential CSRF attack";
            // log.error("oauth callback with invalid state", { state, pendingStates: Array.from(pendingAuths.keys()) });
            let response = format!(
                "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\n\r\n{}",
                html_error(error_msg)
            );
            socket.write_all(response.as_bytes()).await?;
            return Ok(());
        }

        let pending = pending.unwrap();
        let _ = pending.resolve.send(code.clone());

        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n{}",
            HTML_SUCCESS
        );
        socket.write_all(response.as_bytes()).await?;

        Ok(())
    }

    /// Wait for OAuth callback with the given state
    pub async fn wait_for_callback(oauth_state: &str) -> Result<String, Box<dyn Error + Send + Sync>> {
        let (resolve_tx, resolve_rx) = oneshot::channel();
        let (reject_tx, reject_rx) = oneshot::channel();

        {
            let mut pending_guard = PENDING_AUTHS.lock().map_err(|e| format!("Lock error: {}", e))?;
            pending_guard.insert(oauth_state.to_string(), PendingAuth {
                resolve: resolve_tx,
                reject: reject_tx,
                timeout: tokio::time::Instant::now() + Duration::from_millis(CALLBACK_TIMEOUT_MS),
            });
        }

        tokio::select! {
            result = resolve_rx => {
                match result {
                    Ok(code) => Ok(code),
                    Err(_) => Err("Callback channel closed".into()),
                }
            }
            result = reject_rx => {
                match result {
                    Ok(err) => Err(err),
                    Err(_) => Err("Callback reject channel closed".into()),
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(CALLBACK_TIMEOUT_MS)) => {
                {
                    let mut pending_guard = PENDING_AUTHS.lock().map_err(|e| format!("Lock error: {}", e))?;
                    pending_guard.remove(oauth_state);
                }
                Err("OAuth callback timeout - authorization took too long".into())
            }
        }
    }

    /// Cancel pending authentication for an MCP server
    pub fn cancel_pending(mcp_name: &str) {
        let mut pending_guard = PENDING_AUTHS.lock().unwrap();
        if let Some(pending) = pending_guard.remove(mcp_name) {
            let _ = pending.reject.send("Authorization cancelled".into());
        }
    }

    /// Check if the OAuth callback port is in use
    pub async fn is_port_in_use() -> Result<bool, Box<dyn Error + Send + Sync>> {
        match TcpListener::bind(format!("127.0.0.1:{}", OAUTH_CALLBACK_PORT)).await {
            Ok(_) => Ok(false),
            Err(_) => Ok(true),
        }
    }

    /// Stop the OAuth callback server
    pub async fn stop() -> Result<(), Box<dyn Error + Send + Sync>> {
        {
            let mut server_guard = SERVER.lock().map_err(|e| format!("Lock error: {}", e))?;
            if let Some(state) = server_guard.take() {
                let mut state_guard = state.lock().map_err(|e| format!("Lock error: {}", e))?;
                state_guard.running = false;
                // The listener will be dropped, closing the socket
            }
        }

        {
            let mut pending_guard = PENDING_AUTHS.lock().map_err(|e| format!("Lock error: {}", e))?;
            for (name, pending) in pending_guard.drain() {
                let _ = pending.reject.send("OAuth callback server stopped".into());
            }
        }

        // log.info("oauth callback server stopped");
        Ok(())
    }

    /// Check if the OAuth callback server is running
    pub fn is_running() -> bool {
        SERVER.lock().unwrap().is_some()
    }
}

// Re-export main types and functions
pub use mcp_oauth_callback::*;