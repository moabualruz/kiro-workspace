// Template: CLI Command Implementation
// Use this template when creating a new CLI command with clap v4 derive macros
// Replace {{CommandName}} with your command name, {{description}} with command description

use clap::{Parser, Subcommand};

/// {{description}}
#[derive(Parser, Debug)]
#[command(name = "{{command-name}}")]
#[command(about = "{{description}}", long_about = None)]
struct Args {
    /// Subcommand to execute
    #[command(subcommand)]
    command: Commands,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Create a new resource
    Create {
        /// Name of the resource
        #[arg(value_name = "NAME")]
        name: String,

        /// Optional description
        #[arg(short, long)]
        description: Option<String>,
    },

    /// List all resources
    List {
        /// Filter by status
        #[arg(short, long)]
        status: Option<String>,

        /// Sort order (asc/desc)
        #[arg(short, long, default_value = "asc")]
        sort: String,
    },

    /// Delete a resource
    Delete {
        /// ID of resource to delete
        #[arg(value_name = "ID")]
        id: String,

        /// Force deletion without confirmation
        #[arg(short, long)]
        force: bool,
    },
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if args.verbose {
        println!("Verbose mode enabled");
    }

    match args.command {
        Commands::Create { name, description } => {
            println!("Creating resource: {}", name);
            if let Some(desc) = description {
                println!("Description: {}", desc);
            }
            // TODO: Implement create logic
        }
        Commands::List { status, sort } => {
            println!("Listing resources (sort: {})", sort);
            if let Some(s) = status {
                println!("Filter by status: {}", s);
            }
            // TODO: Implement list logic
        }
        Commands::Delete { id, force } => {
            if force {
                println!("Force deleting resource: {}", id);
            } else {
                println!("Deleting resource: {} (confirm first)", id);
            }
            // TODO: Implement delete logic
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_create_command() {
        let args = Args::try_parse_from(&["prog", "create", "my-resource"]);
        assert!(args.is_ok());
    }

    #[test]
    fn test_parse_list_command() {
        let args = Args::try_parse_from(&["prog", "list", "--sort", "desc"]);
        assert!(args.is_ok());
    }
}
