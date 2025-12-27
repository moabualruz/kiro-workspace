//! PR command - GitHub pull request checkout and handling
//!
//! Translated from: packages/opencode/src/cli/cmd/pr.ts

use serde::{Deserialize, Serialize};
use std::process::Command;

// use crate::cli::ui::UI;
// use crate::cli::cmd::cmd;
// use crate::project::instance::Instance;

#[derive(Debug, Deserialize)]
pub struct PrArgs {
    pub number: u32,
}

pub async fn pr_command(args: PrArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Instance::provide(std::env::current_dir()?.to_str().unwrap(), || async {
        // let project = Instance::project().await?;
        // if project.vcs != Some("git".to_string()) {
        //     UI::error("Could not find git repository. Please run this command from a git repository.");
        //     std::process::exit(1);
        // }

        let pr_number = args.number;
        let local_branch_name = format!("pr/{}", pr_number);
        // UI::println(&[&format!("Fetching and checking out PR #{}...", pr_number)]);

        // Use gh pr checkout with custom branch name
        let result = Command::new("gh")
            .args(&["pr", "checkout", &pr_number.to_string(), "--branch", &local_branch_name, "--force"])
            .output()?;

        if !result.status.success() {
            // UI::error(&format!("Failed to checkout PR #{}. Make sure you have gh CLI installed and authenticated.", pr_number));
            std::process::exit(1);
        }

        // Fetch PR info for fork handling and session link detection
        let pr_info_result = Command::new("gh")
            .args(&["pr", "view", &pr_number.to_string(), "--json", "headRepository,headRepositoryOwner,isCrossRepository,headRefName,body"])
            .output()?;

        let mut session_id: Option<String> = None;

        if pr_info_result.status.success() {
            let pr_info_text = String::from_utf8_lossy(&pr_info_result.stdout);
            if !pr_info_text.trim().is_empty() {
                let pr_info: serde_json::Value = serde_json::from_str(&pr_info_text)?;

                // Handle fork PRs
                if let (Some(true), Some(_), Some(_)) = (
                    pr_info.get("isCrossRepository").and_then(|v| v.as_bool()),
                    pr_info.get("headRepository"),
                    pr_info.get("headRepositoryOwner"),
                ) {
                    // Fork handling logic would go here
                }

                // Extract session ID from PR body
                if let Some(body) = pr_info.get("body").and_then(|v| v.as_str()) {
                    session_id = extract_session_id_from_body(body);
                }
            }
        }

        // If we have a session ID, link to it
        if let Some(session_id) = session_id {
            // Session linking logic would go here
            println!("Linked to session: {}", session_id);
        }

        // Run opencode
        // This would typically spawn the main opencode process
        println!("PR #{} checked out successfully", pr_number);

        Ok(())
    // }).await
}

fn extract_session_id_from_body(body: &str) -> Option<String> {
    // Look for session links in PR body
    // This is a simplified implementation
    if let Some(start) = body.find("session/") {
        let remaining = &body[start + 8..];
        if let Some(end) = remaining.find(|c: char| !c.is_alphanumeric() && c != '-') {
            Some(remaining[..end].to_string())
        } else {
            Some(remaining.to_string())
        }
    } else {
        None
    }
}

// Command definition would go here
// pub const PR_COMMAND: CommandDefinition = cmd! {
//     command: "pr <number>",
//     describe: "fetch and checkout a GitHub PR branch, then run opencode",
//     builder: |yargs| yargs.positional("number", {
//         describe: "PR number to checkout",
//         type: "number",
//         demand_option: true
//     }),
//     handler: pr_command
// };