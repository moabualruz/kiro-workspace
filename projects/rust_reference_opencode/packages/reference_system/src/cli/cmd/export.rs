//! Export command - Export session data as JSON
//!
//! Translated from: packages/opencode/src/cli/cmd/export.ts

use serde::{Deserialize, Serialize};

// use crate::session::Session;
// use crate::cli::cmd::cmd;
// use crate::cli::bootstrap::bootstrap;
// use crate::cli::ui::UI;

#[derive(Debug, Deserialize)]
pub struct ExportArgs {
    pub session_id: Option<String>,
}

pub async fn export_command(args: ExportArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // bootstrap(std::env::current_dir()?.to_str().unwrap(), || async {
        let session_id = args.session_id;
        eprintln!("Exporting session: {}", session_id.as_ref().unwrap_or(&"latest".to_string()));

        if session_id.is_none() {
            // UI::empty();
            // prompts.intro("Export session");

            // Interactive session selection would go here
            // let sessions = Session::list().await?;
            // ... prompt user to select session
        }

        // let session_data = Session::get(&session_id.unwrap_or_default()).await?;
        // let json = serde_json::to_string_pretty(&session_data)?;
        // println!("{}", json);

        Ok(())
    // }).await
}

// Command definition would go here
// pub const EXPORT_COMMAND: CommandDefinition = cmd! {
//     command: "export [sessionID]",
//     describe: "export session data as JSON",
//     builder: |yargs| yargs.positional("sessionID", {
//         describe: "session id to export",
//         type: "string"
//     }),
//     handler: export_command
// };