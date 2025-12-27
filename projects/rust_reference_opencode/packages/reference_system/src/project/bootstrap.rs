//! Project bootstrap module - Instance initialization and setup
//!
//! Translated from: packages/opencode/src/project/bootstrap.ts

// use crate::plugin::Plugin;
// use crate::share::share::Share;
// use crate::format::Format;
// use crate::lsp::lsp::LSP;
// use crate::file::watcher::FileWatcher;
// use crate::file::file::File;
// use crate::project::project::Project;
// use crate::bus::Bus;
// use crate::command::Command;
// use crate::project::instance::Instance;
// use crate::project::vcs::Vcs;
// use crate::util::log::Log;
// use crate::share::share_next::ShareNext;

/// Bootstrap the instance with all required services
pub async fn instance_bootstrap() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Log::default().info("bootstrapping", serde_json::json!({
    //     "directory": Instance::directory().await?
    // }));

    // Plugin::init().await?;
    // Share::init().await?;
    // ShareNext::init().await?;
    // Format::init().await?;
    // LSP::init().await?;
    // FileWatcher::init().await?;
    // File::init().await?;
    // Vcs::init().await?;

    // Bus::subscribe(Command::event_executed(), |payload: serde_json::Value| {
    //     if let Some(name) = payload.get("properties").and_then(|p| p.get("name")).and_then(|n| n.as_str()) {
    //         if name == Command::default_init() {
    //             let rt = tokio::runtime::Runtime::new().unwrap();
    //             rt.block_on(async {
    //                 let project_id = Instance::project().await.unwrap().id;
    //                 Project::set_initialized(&project_id).await.unwrap();
    //             });
    //         }
    //     }
    // });

    Ok(())
}