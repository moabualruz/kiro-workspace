mod cli;
mod commands;
mod config;
mod error;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use cli::Args;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let args = Args::parse();

    if args.verbose {
        tracing::info!("Verbose mode enabled");
    }

    // Execute the appropriate command
    args.command.execute().await?;

    Ok(())
}
