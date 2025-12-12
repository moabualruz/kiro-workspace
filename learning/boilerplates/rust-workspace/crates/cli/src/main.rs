use anyhow::Result;
use clap::Parser;
use workspace_lib::format_message;

#[derive(Parser, Debug)]
#[command(name = "workspace-cli")]
#[command(about = "CLI using shared workspace library")]
struct Args {
    #[arg(value_name = "MESSAGE")]
    message: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let formatted = format_message(&args.message);
    println!("{}", formatted);
    Ok(())
}
