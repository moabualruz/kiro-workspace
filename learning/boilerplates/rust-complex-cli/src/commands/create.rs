use clap::Parser;

/// Create a new resource
#[derive(Parser, Debug)]
pub struct CreateCommand {
    /// Name of the resource
    #[arg(value_name = "NAME")]
    pub name: String,

    /// Optional description
    #[arg(short, long)]
    pub description: Option<String>,

    /// Tags for the resource
    #[arg(short, long)]
    pub tags: Vec<String>,
}

impl CreateCommand {
    pub async fn execute(&self) -> anyhow::Result<()> {
        tracing::info!("Creating resource: {}", self.name);

        if let Some(desc) = &self.description {
            tracing::debug!("Description: {}", desc);
        }

        if !self.tags.is_empty() {
            tracing::debug!("Tags: {:?}", self.tags);
        }

        println!("Resource '{}' created successfully", self.name);
        Ok(())
    }
}
