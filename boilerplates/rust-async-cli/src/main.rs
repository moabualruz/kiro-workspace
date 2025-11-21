use anyhow::Result;
use clap::Parser;
use tokio::time::{sleep, Duration};

#[derive(Parser, Debug)]
#[command(name = "async-cli")]
#[command(about = "Async CLI with concurrent operations")]
struct Args {
    #[arg(short, long, default_value = "3")]
    tasks: usize,

    #[arg(short, long)]
    verbose: bool,
}

async fn process_task(id: usize, verbose: bool) -> Result<String> {
    if verbose {
        println!("Starting task {}", id);
    }

    sleep(Duration::from_millis(100 * id as u64)).await;

    if verbose {
        println!("Completed task {}", id);
    }

    Ok(format!("Task {} result", id))
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        println!("Running {} concurrent tasks", args.tasks);
    }

    let mut handles = vec![];

    for i in 0..args.tasks {
        let verbose = args.verbose;
        let handle = tokio::spawn(async move {
            process_task(i, verbose).await
        });
        handles.push(handle);
    }

    for handle in handles {
        let result = handle.await??;
        println!("{}", result);
    }

    Ok(())
}
