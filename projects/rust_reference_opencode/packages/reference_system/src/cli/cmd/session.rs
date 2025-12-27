use clap::{Arg, Command, ArgMatches};
use std::io::{self, Write};
use std::process::Stdio;
use tokio::process::Command as TokioCommand;
use crate::cli::cmd::cmd;
use crate::session::Session;
use crate::cli::bootstrap::bootstrap;
use crate::util::locale::Locale;

pub struct SessionCommand;

impl crate::cli::cmd::CommandModule<(), ()> for SessionCommand {
    fn command(&self) -> Command {
        Command::new("session")
            .about("manage sessions")
            .subcommand_required(true)
            .subcommand(SessionListCommand.command())
    }

    fn handler(&self, _args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}

pub struct SessionListCommand;

impl crate::cli::cmd::CommandModule<(), SessionListArgs> for SessionListCommand {
    fn command(&self) -> Command {
        Command::new("list")
            .about("list sessions")
            .arg(
                Arg::new("max-count")
                    .short('n')
                    .long("max-count")
                    .help("limit to N most recent sessions")
                    .value_parser(clap::value_parser!(usize))
            )
            .arg(
                Arg::new("format")
                    .long("format")
                    .help("output format")
                    .value_parser(["table", "json"])
                    .default_value("table")
            )
    }

    fn handler(&self, args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let rt = tokio::runtime::Runtime::new()?;

        rt.block_on(async {
            let current_dir = std::env::current_dir()?;
            bootstrap(&current_dir.to_string_lossy(), || async {
                let mut sessions = Vec::new();
                let mut session_stream = Session::list().await?;

                while let Some(session) = session_stream.next().await {
                    if session.parent_id.is_none() {
                        sessions.push(session);
                    }
                }

                sessions.sort_by(|a, b| b.time.updated.cmp(&a.time.updated));

                let limited_sessions = if let Some(max_count) = args.get_one::<usize>("max-count") {
                    sessions.into_iter().take(*max_count).collect()
                } else {
                    sessions
                };

                if limited_sessions.is_empty() {
                    return Ok(());
                }

                let output = match args.get_one::<String>("format").map(|s| s.as_str()) {
                    Some("json") => format_session_json(&limited_sessions),
                    _ => format_session_table(&limited_sessions),
                };

                let should_paginate = atty::is(atty::Stream::Stdout)
                    && args.get_one::<usize>("max-count").is_none()
                    && args.get_one::<String>("format").map(|s| s == "table").unwrap_or(true);

                if should_paginate {
                    let mut child = TokioCommand::new("less")
                        .args(["-R", "-S"])
                        .stdin(Stdio::piped())
                        .stdout(Stdio::inherit())
                        .stderr(Stdio::inherit())
                        .spawn()?;

                    if let Some(mut stdin) = child.stdin.take() {
                        tokio::io::AsyncWriteExt::write_all(&mut stdin, output.as_bytes()).await?;
                    }

                    child.wait().await?;
                } else {
                    println!("{}", output);
                }

                Ok(())
            }).await
        })
    }
}

fn format_session_table(sessions: &[SessionInfo]) -> String {
    let mut lines = Vec::new();

    let max_id_width = sessions.iter().map(|s| s.id.len()).max().unwrap_or(0).max(20);
    let max_title_width = sessions.iter().map(|s| s.title.len()).max().unwrap_or(0).max(25);

    let header = format!(
        "Session ID{}  Title{}  Updated",
        " ".repeat(max_id_width.saturating_sub(10)),
        " ".repeat(max_title_width.saturating_sub(5))
    );
    lines.push(header);
    lines.push("─".repeat(header.len()));

    for session in sessions {
        let truncated_title = Locale::truncate(&session.title, max_title_width);
        let time_str = Locale::today_time_or_date_time(session.time.updated);
        let line = format!(
            "{:<width_id$}  {:<width_title$}  {}",
            session.id,
            truncated_title,
            time_str,
            width_id = max_id_width,
            width_title = max_title_width
        );
        lines.push(line);
    }

    lines.join("\n")
}

fn format_session_json(sessions: &[SessionInfo]) -> String {
    let json_data: Vec<_> = sessions.iter().map(|session| {
        serde_json::json!({
            "id": session.id,
            "title": session.title,
            "updated": session.time.updated,
            "created": session.time.created,
            "projectId": session.project_id,
            "directory": session.directory,
        })
    }).collect();

    serde_json::to_string_pretty(&json_data).unwrap_or_default()
}

#[derive(Debug, Clone)]
pub struct SessionListArgs {
    pub max_count: Option<usize>,
    pub format: String,
}

#[derive(Debug, Clone)]
pub struct SessionInfo {
    pub id: String,
    pub title: String,
    pub time: SessionTime,
    pub project_id: String,
    pub directory: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SessionTime {
    pub updated: chrono::DateTime<chrono::Utc>,
    pub created: chrono::DateTime<chrono::Utc>,
}
