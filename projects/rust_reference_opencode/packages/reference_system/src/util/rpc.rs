use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::oneshot;

pub mod rpc {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RpcRequest {
        pub method: String,
        pub input: serde_json::Value,
        pub id: u64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RpcResponse {
        pub result: serde_json::Value,
        pub id: u64,
    }

    pub type RpcHandler = Box<dyn Fn(serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = serde_json::Value> + Send + Sync>> + Send + Sync>;

    pub struct RpcServer {
        handlers: HashMap<String, RpcHandler>,
    }

    impl RpcServer {
        pub fn new() -> Self {
            RpcServer {
                handlers: HashMap::new(),
            }
        }

        pub fn register<F>(&mut self, method: &str, handler: F)
        where
            F: Fn(serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = serde_json::Value> + Send + Sync>> + Send + Sync + 'static,
        {
            self.handlers.insert(method.to_string(), Box::new(handler));
        }

        pub async fn handle_message(&self, message: &str) -> Option<String> {
            if let Ok(request) = serde_json::from_str::<RpcRequest>(message) {
                if let Some(handler) = self.handlers.get(&request.method) {
                    let result = handler(request.input).await;
                    let response = RpcResponse {
                        result,
                        id: request.id,
                    };
                    return Some(serde_json::to_string(&response).unwrap());
                }
            }
            None
        }
    }

    pub struct RpcClient {
        sender: tokio::sync::mpsc::UnboundedSender<String>,
        pending: Arc<Mutex<HashMap<u64, oneshot::Sender<serde_json::Value>>>>,
        next_id: Arc<Mutex<u64>>,
    }

    impl RpcClient {
        pub fn new(sender: tokio::sync::mpsc::UnboundedSender<String>) -> Self {
            RpcClient {
                sender,
                pending: Arc::new(Mutex::new(HashMap::new())),
                next_id: Arc::new(Mutex::new(0)),
            }
        }

        pub async fn call(&self, method: &str, input: serde_json::Value) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
            let id = {
                let mut next_id = self.next_id.lock().await;
                let id = *next_id;
                *next_id += 1;
                id
            };

            let (tx, rx) = oneshot::channel();

            {
                let mut pending = self.pending.lock().await;
                pending.insert(id, tx);
            }

            let request = RpcRequest {
                method: method.to_string(),
                input,
                id,
            };

            let message = serde_json::to_string(&request)?;
            self.sender.send(message)?;

            let result = rx.await?;
            Ok(result)
        }

        pub async fn handle_response(&self, response: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            if let Ok(rpc_response) = serde_json::from_str::<RpcResponse>(response) {
                let mut pending = self.pending.lock().await;
                if let Some(sender) = pending.remove(&rpc_response.id) {
                    let _ = sender.send(rpc_response.result);
                }
            }
            Ok(())
        }
    }
