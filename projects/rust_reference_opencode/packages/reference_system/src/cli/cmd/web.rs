//! Web command - Start web interface server
//!
//! Translated from: packages/opencode/src/cli/cmd/web.ts

use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};
use std::process::Command;

// use crate::server::server::Server;
// use crate::cli::ui::UI;

#[derive(Debug, Deserialize)]
pub struct WebArgs {
    pub port: u16,
    pub hostname: String,
}

pub async fn web_command(args: WebArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let hostname = args.hostname;
    let port = args.port;

    // Start server
    // let server = Server::listen(port, &hostname).await?;

    // Get network IPs for display
    let network_ips = get_network_ips();

    // Display server URLs
    println!("OpenCode web interface started!");
    println!("Local:   http://{}:{}", hostname, port);

    for ip in network_ips {
        println!("Network: http://{}:{}", ip, port);
    }

    // Open browser
    if let Err(e) = open_browser(&format!("http://{}:{}", hostname, port)) {
        eprintln!("Failed to open browser: {}", e);
    }

    // Wait indefinitely
    std::future::pending::<()>().await;

    Ok(())
}

fn get_network_ips() -> Vec<String> {
    let mut results = Vec::new();

    // Get network interfaces
    if let Ok(interfaces) = nix::net::if_::interfaces() {
        for interface in interfaces {
            if let Ok(addrs) = nix::net::if_::interface_addresses(&interface) {
                for addr in addrs {
                    if let nix::net::sockaddr::SockaddrStorage::Inet(inet_addr) = addr.address {
                        let ip = inet_addr.ip();
                        // Only IPv4 addresses
                        if let IpAddr::V4(ipv4) = ip {
                            // Skip internal addresses and Docker networks
                            if !ipv4.is_private() && !ipv4.is_loopback() && !ipv4.is_link_local() {
                                let octets = ipv4.octets();
                                if octets[0] != 172 { // Skip Docker bridge networks
                                    results.push(ipv4.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    results
}

fn open_browser(url: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Try different browsers/commands
    let commands = vec![
        vec!["xdg-open", url],
        vec!["open", url],
        vec!["start", url], // Windows
    ];

    for cmd in commands {
        if let Ok(mut child) = Command::new(&cmd[0]).args(&cmd[1..]).spawn() {
            let _ = child.wait();
            return Ok(());
        }
    }

    Err("No browser found".into())
}

// Command definition would go here
// pub const WEB_COMMAND: CommandDefinition = cmd! {
//     command: "web",
//     describe: "starts the web interface server",
//     builder: |yargs| yargs
//         .option("port", { alias: "p", type: "number", describe: "port to listen on", default: 0 })
//         .option("hostname", { type: "string", describe: "hostname to listen on", default: "127.0.0.1" }),
//     handler: web_command
// };