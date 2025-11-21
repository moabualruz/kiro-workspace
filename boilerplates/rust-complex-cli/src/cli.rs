use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::commands::{CreateCommand, ListCommand, DeleteCommand};

/// A complex CLI application with modular architecture
#[derive(Parser, Debug)]
#[command(name = "complex-cli")]
#[command(about = "A complex CLI application with modular architecture", long_about = None)]
#[command(version)]
pub struct Args {
    /// Configuration file path
    #[arg(short, long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Subcommand to execute
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create a new resource
    Create(CreateCommand),

    /// List resources
    List(ListCommand),

    /// Delete a resource
    Delete(DeleteCommand),
}

impl Commands {
    pub async fn execute(&self) -> anyhow::Result<()> {
        match self {
            Commands::Create(cmd) => cmd.execute().await,
            Commands::List(cmd) => cmd.execute().await,
            Commands::Delete(cmd) => cmd.execute().await,
        }
    }
}
