use clap::{Command, ArgMatches};
use std::time::Duration;
use tokio::time::sleep;
use crate::global::Global;
use crate::cli::bootstrap::bootstrap;
use crate::cli::cmd::cmd;

pub mod config;
pub mod file;
pub mod lsp;
pub mod ripgrep;
pub mod scrap;
pub mod skill;
pub mod snapshot;

pub use config::ConfigCommand;
pub use file::FileCommand;
pub use lsp::LSPCommand;
pub use ripgrep::RipgrepCommand;
pub use scrap::ScrapCommand;
pub use skill::SkillCommand;
pub use snapshot::SnapshotCommand;

pub struct DebugCommand;

impl crate::cli::cmd::CommandModule<(), ()> for DebugCommand {
    fn command(&self) -> Command {
        Command::new("debug")
            .subcommand_required(true)
            .subcommand(ConfigCommand.command())
            .subcommand(LSPCommand.command())
            .subcommand(RipgrepCommand.command())
            .subcommand(FileCommand.command())
            .subcommand(ScrapCommand.command())
            .subcommand(SkillCommand.command())
            .subcommand(SnapshotCommand.command())
            .subcommand(PathsCommand.command())
            .subcommand(WaitCommand.command())
    }

    fn handler(&self, _args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}

pub struct PathsCommand;

impl crate::cli::cmd::CommandModule<(), ()> for PathsCommand {
    fn command(&self) -> Command {
        Command::new("paths")
            .about("show global paths")
    }

    fn handler(&self, _args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        for (key, value) in Global::paths() {
            println!("{:<10} {}", key, value);
        }
        Ok(())
    }
}

pub struct WaitCommand;

impl crate::cli::cmd::CommandModule<(), ()> for WaitCommand {
    fn command(&self) -> Command {
        Command::new("wait")
            .about("wait for 24 hours (debug command)")
    }

    fn handler(&self, _args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let rt = tokio::runtime::Runtime::new()?;

        rt.block_on(async {
            bootstrap(&std::env::current_dir()?.to_string_lossy(), || async {
                sleep(Duration::from_secs(24 * 60 * 60)).await;
                Ok(())
            }).await
        })
    }
}
