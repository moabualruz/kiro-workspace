use crate::file::ripgrep::Ripgrep;
use crate::global::Global;
use crate::util::filesystem::Filesystem;
use crate::config::config::Config;
use crate::skill::Skill;
use crate::project::instance::Instance;
use crate::provider::provider::Provider;
use std::path::Path;
use std::collections::HashSet;

pub mod SystemPrompt {
    use super::*;

    const PROMPT_ANTHROPIC: &str = include_str!("prompt/anthropic.txt");
    const PROMPT_ANTHROPIC_WITHOUT_TODO: &str = include_str!("prompt/qwen.txt");
    const PROMPT_POLARIS: &str = include_str!("prompt/polaris.txt");
    const PROMPT_BEAST: &str = include_str!("prompt/beast.txt");
    const PROMPT_GEMINI: &str = include_str!("prompt/gemini.txt");
    const PROMPT_ANTHROPIC_SPOOF: &str = include_str!("prompt/anthropic_spoof.txt");
    const PROMPT_CODEX: &str = include_str!("prompt/codex.txt");

    pub fn header(provider_id: &str) -> Vec<String> {
        if provider_id.contains("anthropic") {
            vec![PROMPT_ANTHROPIC_SPOOF.trim().to_string()]
        } else {
            vec![]
        }
    }

    pub fn provider(model: &Provider::Model) -> Vec<String> {
        if model.api.id.contains("gpt-5") {
            vec![PROMPT_CODEX.to_string()]
        } else if model.api.id.contains("gpt-") || model.api.id.contains("o1") || model.api.id.contains("o3") {
            vec![PROMPT_BEAST.to_string()]
        } else if model.api.id.contains("gemini-") {
            vec![PROMPT_GEMINI.to_string()]
        } else if model.api.id.contains("claude") {
            vec![PROMPT_ANTHROPIC.to_string()]
        } else if model.api.id.contains("polaris-alpha") {
            vec![PROMPT_POLARIS.to_string()]
        } else {
            vec![PROMPT_ANTHROPIC_WITHOUT_TODO.to_string()]
        }
    }

    pub async fn environment() -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        let project = Instance::project().await?;
        let is_git_repo = project.vcs == "git";
        let directory = Instance::directory().await?;

        let files_info = if is_git_repo {
            Ripgrep::tree(&serde_json::json!({
                "cwd": &directory,
                "limit": 200
            })).await?
        } else {
            String::new()
        };

        Ok(vec![format!(
            r#"Here is some useful information about the environment you are running in:
<env>
  Working directory: {}
  Is directory a git repo: {}
  Platform: {}
  Today's date: {}
</env>
<files>
  {}
</files>"#,
            directory,
            if is_git_repo { "yes" } else { "no" },
            std::env::consts::OS,
            chrono::Utc::now().format("%a %b %d %Y"),
            files_info
        )])
    }

    const LOCAL_RULE_FILES: [&str; 3] = ["AGENTS.md", "CLAUDE.md", "CONTEXT.md"];

    fn global_rule_files() -> Vec<String> {
        let home = std::env::var("HOME").unwrap_or_default();
        vec![
            format!("{}/AGENTS.md", Global::path_config()),
            format!("{}/.claude/CLAUDE.md", home),
        ]
    }

    pub async fn custom() -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        let config = Config::get().await?;
        let mut paths: HashSet<String> = HashSet::new();
        let directory = Instance::directory().await?;
        let worktree = Instance::worktree().await?;

        // Check local rule files
        for local_rule_file in LOCAL_RULE_FILES.iter() {
            let matches = Filesystem::find_up(local_rule_file, &directory, &worktree).await?;
            if !matches.is_empty() {
                for m in matches {
                    paths.insert(m);
                }
                break;
            }
        }

        // Check global rule files
        for global_rule_file in global_rule_files() {
            if Path::new(&global_rule_file).exists() {
                paths.insert(global_rule_file);
                break;
            }
        }

        // Check config instructions
        if let Some(instructions) = config.instructions {
            for mut instruction in instructions {
                let home = std::env::var("HOME").unwrap_or_default();
                
                if instruction.starts_with("~/") {
                    instruction = format!("{}/{}", home, &instruction[2..]);
                }
                
                let matches: Vec<String> = if Path::new(&instruction).is_absolute() {
                    // Use glob pattern matching
                    let parent = Path::new(&instruction).parent()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let pattern = Path::new(&instruction).file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_default();
                    
                    glob::glob(&format!("{}/{}", parent, pattern))
                        .map(|entries| {
                            entries.filter_map(|e| e.ok())
                                .map(|p| p.to_string_lossy().to_string())
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Filesystem::glob_up(&instruction, &directory, &worktree)
                        .await
                        .unwrap_or_default()
                };
                
                for m in matches {
                    paths.insert(m);
                }
            }
        }

        // Read and return contents with path prefixes
        let mut results = Vec::new();
        for path in paths {
            match std::fs::read_to_string(&path) {
                Ok(content) if !content.is_empty() => {
                    results.push(format!("Instructions from: {}\n{}", path, content));
                }
                _ => {}
            }
        }

        Ok(results)
    }
}
