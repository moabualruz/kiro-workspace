use clap::Parser;

/// List resources
#[derive(Parser, Debug)]
pub struct ListCommand {
    /// Filter by status
    #[arg(short, long)]
    pub status: Option<String>,

    /// Sort order (asc/desc)
    #[arg(short, long, default_value = "asc")]
    pub sort: String,

    /// Limit number of results
    #[arg(short, long)]
    pub limit: Option<usize>,
}

impl ListCommand {
    pub async fn execute(&self) -> anyhow::Result<()> {
        tracing::info!("Listing resources (sort: {})", self.sort);

        if let Some(status) = &self.status {
            tracing::debug!("Filter by status: {}", status);
        }

        if let Some(limit) = self.limit {
            tracing::debug!("Limit: {}", limit);
        }

        println!("Resources:");
        println!("  - Resource 1");
        println!("  - Resource 2");
        println!("  - Resource 3");

        Ok(())
    }
}
