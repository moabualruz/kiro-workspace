//! ACP command - Agent Client Protocol server
//!
//! Translated from: packages/opencode/src/cli/cmd/acp.ts

use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::oneshot;

// use crate::util::log::Log;
// use crate::cli::bootstrap::bootstrap;
// use crate::cli::cmd::cmd;
// use crate::acp::agent::ACP;
// use crate::server::server::Server;
// use crate::sdk::create_opencode_client;

#[derive(Debug, Deserialize)]
pub struct AcpArgs {
    pub cwd: String,
    pub port: u16,
    pub hostname: String,
}

pub async fn acp_command(args: AcpArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // log.info("Starting ACP command");

    // Set up unhandled rejection handler
    std::panic::set_hook(Box::new(|panic_info| {
        eprintln!("Unhandled panic: {:?}", panic_info);
    }));

    bootstrap(&args.cwd, || async {
        // Start server
        // let server = Server::listen(args.port, &args.hostname).await?;

        // Create SDK client
        // let base_url = format!("http://{}:{}", server.hostname, server.port);
        // let sdk = create_opencode_client(&base_url)?;

        // Set up NDJSON streams
        // let (input_tx, input_rx) = oneshot::channel();
        // let (output_tx, output_rx) = oneshot::channel();

        // Spawn stdin reader
        tokio::spawn(async move {
            let mut stdin = io::stdin();
            let mut buffer = [0; 1024];
            loop {
                match stdin.read(&mut buffer) {
                    Ok(0) => break, // EOF
                    Ok(n) => {
                        // Send data to input stream
                        // input_tx.send(buffer[..n].to_vec()).ok();
                    }
                    Err(e) => {
                        eprintln!("Stdin read error: {}", e);
                        break;
                    }
                }
            }
        });

        // Spawn stdout writer
        tokio::spawn(async move {
            // let mut stdout = io::stdout();
            // while let Ok(data) = output_rx.recv().await {
            //     stdout.write_all(&data).await.ok();
            //     stdout.flush().await.ok();
            // }
        });

        // Initialize ACP agent
        // let agent = ACP::init(sdk).await?;

        // Set up agent connection
        // let connection = AgentSideConnection::new(
        //     move |conn| agent.create(conn, sdk.clone()),
        //     stream
        // );

        // log.info("setup connection");

        // Wait for stdin to end
        tokio::signal::ctrl_c().await?;
        Ok(())
    }).await
}

// Command definition would go here
// pub const ACP_COMMAND: CommandDefinition = cmd! {
//     command: "acp",
//     describe: "start ACP (Agent Client Protocol) server",
//     builder: |yargs| {
//         yargs
//             .option("cwd", {
//                 describe: "working directory",
//                 type: "string",
//                 default: std::env::current_dir().unwrap().to_string_lossy(),
//             })
//             .option("port", {
//                 type: "number",
//                 describe: "port to listen on",
//                 default: 0,
//             })
//             .option("hostname", {
//                 type: "string",
//                 describe: "hostname to listen on",
//                 default: "127.0.0.1",
//             })
//     },
//     handler: acp_command
// };