use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "cli-with-config")]
#[command(about = "CLI with configuration file support")]
struct Args {
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    #[arg(short, long)]
    verbose: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    app: AppConfig,
}

#[derive(Debug, Serialize, Deserialize)]
struct AppConfig {
    name: String,
    version: String,
    debug: bool,
}

impl Config {
    fn from_file(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }

    fn default() -> Self {
        Config {
            app: AppConfig {
                name: "cli-with-config".to_string(),
                version: "0.1.0".to_string(),
                debug: false,
            },
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let config = if let Some(config_path) = args.config {
        Config::from_file(&config_path)?
    } else {
        Config::default()
    };

    if args.verbose {
        println!("Config: {:?}", config);
    }

    println!("App: {} v{}", config.app.name, config.app.version);

    Ok(())
}
