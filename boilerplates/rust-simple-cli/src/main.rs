use anyhow::Result;
use clap::Parser;
use colored::*;

/// A simple CLI application
#[derive(Parser, Debug)]
#[command(name = "simple-cli")]
#[command(about = "A simple CLI application demonstrating basic Rust patterns", long_about = None)]
#[command(version)]
struct Args {
    /// Name to greet
    #[arg(value_name = "NAME")]
    name: String,

    /// Number of times to greet
    #[arg(short, long, default_value = "1")]
    count: u32,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        eprintln!("{}", "Verbose mode enabled".cyan());
    }

    for i in 1..=args.count {
        let greeting = format!("Hello, {}!", args.name);
        if args.verbose {
            println!("{} {}", i.to_string().yellow(), greeting.green());
        } else {
            println!("{}", greeting);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_args_minimal() {
        let args = Args::try_parse_from(&["prog", "Alice"]);
        assert!(args.is_ok());
        let args = args.unwrap();
        assert_eq!(args.name, "Alice");
        assert_eq!(args.count, 1);
    }

    #[test]
    fn test_parse_args_with_count() {
        let args = Args::try_parse_from(&["prog", "Bob", "--count", "3"]);
        assert!(args.is_ok());
        let args = args.unwrap();
        assert_eq!(args.name, "Bob");
        assert_eq!(args.count, 3);
    }

    #[test]
    fn test_parse_args_verbose() {
        let args = Args::try_parse_from(&["prog", "Charlie", "--verbose"]);
        assert!(args.is_ok());
        let args = args.unwrap();
        assert!(args.verbose);
    }
}
