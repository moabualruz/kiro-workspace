pub mod client;
pub mod server;

pub use client::*;
pub use server::*;

use crate::client::create_opencode_client;
use crate::server::{create_opencode_server, ServerOptions};

#[derive(Debug, Clone)]
pub struct OpencodeInstance {
    pub client: opencode_client::Client,
    pub server: opencode_server::Server,
}

pub async fn create_opencode(options: Option<ServerOptions>) -> Result<OpencodeInstance, Box<dyn std::error::Error + Send + Sync>> {
    let server = create_opencode_server(options.unwrap_or_default()).await?;

    let client = create_opencode_client(&format!("http://{}", server.url()));

    Ok(OpencodeInstance {
        client,
        server,
    })
}
