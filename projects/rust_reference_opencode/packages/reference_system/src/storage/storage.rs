use std::path::Path;
use std::fs;
use std::sync::Arc;
use tokio::sync::Mutex;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use crate::util::log::Log;
use crate::global::Global;
use crate::util::lazy::lazy;
use crate::util::lock::Lock;

pub mod storage {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log.create("storage");
    }

    #[derive(Debug)]
    pub struct NotFoundError {
        pub message: String,
    }

    impl std::fmt::Display for NotFoundError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "Resource not found: {}", self.message)
        }
    }

    impl std::error::Error for NotFoundError {}

    type Migration = Box<dyn Fn(String) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync>;

    lazy_static::lazy_static! {
        static ref MIGRATIONS: Vec<Migration> = vec![
            Box::new(|dir: String| {
                Box::pin(async move {
                    let project_dir = Path::new(&dir).parent().unwrap().join("project");
                    if !project_dir.exists() {
                        return Ok(());
                    }

                    for entry in WalkDir::new(&project_dir).min_depth(1).max_depth(1) {
                        let entry = entry?;
                        if !entry.file_type().is_dir() {
                            continue;
                        }

                        let project_dir_name = entry.file_name().to_string_lossy().to_string();
                        LOG.info(&format!("migrating project {}", project_dir_name));

                        let mut project_id = project_dir_name.clone();
                        let full_project_dir = entry.path();
                        let mut worktree = "/".to_string();

                        if project_id != "global" {
                            // Look for message files to find worktree
                            for msg_entry in WalkDir::new(full_project_dir.join("storage/session/message"))
                                .into_iter()
                                .filter_map(|e| e.ok())
                                .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
                            {
                                if let Ok(content) = fs::read_to_string(msg_entry.path()) {
                                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                                        if let Some(path) = json.get("path") {
                                            if let Some(root) = path.get("root") {
                                                if let Some(root_str) = root.as_str() {
                                                    worktree = root_str.to_string();
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if worktree == "/" {
                                continue;
                            }

                            if !Path::new(&worktree).exists() {
                                continue;
                            }

                            // Get git root commit
                            let git_output = std::process::Command::new("git")
                                .args(&["rev-list", "--max-parents=0", "--all"])
                                .current_dir(&worktree)
                                .output()
                                .ok();

                            if let Some(output) = git_output {
                                if output.status.success() {
                                    let commits: Vec<String> = String::from_utf8_lossy(&output.stdout)
                                        .lines()
                                        .map(|s| s.trim().to_string())
                                        .filter(|s| !s.is_empty())
                                        .collect();

                                    if let Some(first_commit) = commits.first() {
                                        project_id = first_commit.clone();
                                    } else {
                                        continue;
                                    }
                                } else {
                                    continue;
                                }
                            } else {
                                continue;
                            }

                            // Write project file
                            let project_file = Path::new(&dir).join("project").join(format!("{}.json", project_id));
                            let project_data = serde_json::json!({
                                "id": project_id,
                                "vcs": "git",
                                "worktree": worktree,
                                "time": {
                                    "created": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis(),
                                    "initialized": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis()
                                }
                            });

                            fs::create_dir_all(project_file.parent().unwrap())?;
                            fs::write(&project_file, serde_json::to_string_pretty(&project_data)?)?;

                            LOG.info(&format!("migrating sessions for project {}", project_id));

                            // Migrate sessions
                            for session_entry in WalkDir::new(full_project_dir.join("storage/session/info"))
                                .into_iter()
                                .filter_map(|e| e.ok())
                                .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
                            {
                                let dest = Path::new(&dir).join("session").join(&project_id).join(session_entry.file_name());
                                LOG.info("copying", serde_json::json!({
                                    "sessionFile": session_entry.path(),
                                    "dest": dest
                                }));

                                if let Ok(content) = fs::read_to_string(session_entry.path()) {
                                    if let Ok(session) = serde_json::from_str::<serde_json::Value>(&content) {
                                        fs::create_dir_all(dest.parent().unwrap())?;
                                        fs::write(&dest, serde_json::to_string_pretty(&session)?)?;

                                        if let Some(session_id) = session.get("id").and_then(|id| id.as_str()) {
                                            LOG.info(&format!("migrating messages for session {}", session_id));

                                            // Migrate messages
                                            for msg_entry in WalkDir::new(full_project_dir.join(format!("storage/session/message/{}", session_id)))
                                                .into_iter()
                                                .filter_map(|e| e.ok())
                                                .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
                                            {
                                                let dest = Path::new(&dir).join("message").join(session_id).join(msg_entry.file_name());
                                                LOG.info("copying", serde_json::json!({
                                                    "msgFile": msg_entry.path(),
                                                    "dest": dest
                                                }));

                                                if let Ok(msg_content) = fs::read_to_string(msg_entry.path()) {
                                                    if let Ok(message) = serde_json::from_str::<serde_json::Value>(&msg_content) {
                                                        fs::create_dir_all(dest.parent().unwrap())?;
                                                        fs::write(&dest, serde_json::to_string_pretty(&message)?)?;

                                                        if let Some(msg_id) = message.get("id").and_then(|id| id.as_str()) {
                                                            LOG.info(&format!("migrating parts for message {}", msg_id));

                                                            // Migrate parts
                                                            for part_entry in WalkDir::new(full_project_dir.join(format!("storage/session/part/{}/{}", session_id, msg_id)))
                                                                .into_iter()
                                                                .filter_map(|e| e.ok())
                                                                .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
                                                            {
                                                                let dest = Path::new(&dir).join("part").join(msg_id).join(part_entry.file_name());

                                                                if let Ok(part_content) = fs::read_to_string(part_entry.path()) {
                                                                    if let Ok(part) = serde_json::from_str::<serde_json::Value>(&part_content) {
                                                                        fs::create_dir_all(dest.parent().unwrap())?;
                                                                        fs::write(&dest, serde_json::to_string_pretty(&part)?)?;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(())
                })
            }),
            Box::new(|dir: String| {
                Box::pin(async move {
                    for entry in WalkDir::new(Path::new(&dir).join("session"))
                        .into_iter()
                        .filter_map(|e| e.ok())
                        .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
                    {
                        if let Ok(content) = fs::read_to_string(entry.path()) {
                            if let Ok(mut session) = serde_json::from_str::<serde_json::Value>(&content) {
                                if session.get("projectID").is_none() {
                                    continue;
                                }

                                if let Some(summary) = session.get("summary") {
                                    if let Some(diffs) = summary.get("diffs") {
                                        // Write session_diff
                                        let diff_file = Path::new(&dir).join("session_diff").join(format!("{}.json", session["id"].as_str().unwrap()));
                                        fs::create_dir_all(diff_file.parent().unwrap())?;
                                        fs::write(&diff_file, serde_json::to_string_pretty(diffs)?)?;

                                        // Update session summary
                                        let additions: i64 = diffs.as_array().unwrap().iter()
                                            .map(|d| d.get("additions").and_then(|a| a.as_i64()).unwrap_or(0))
                                            .sum();
                                        let deletions: i64 = diffs.as_array().unwrap().iter()
                                            .map(|d| d.get("deletions").and_then(|d| d.as_i64()).unwrap_or(0))
                                            .sum();

                                        if let Some(summary_obj) = session.get_mut("summary") {
                                            if let Some(summary_map) = summary_obj.as_object_mut() {
                                                summary_map.insert("additions".to_string(), serde_json::json!(additions));
                                                summary_map.insert("deletions".to_string(), serde_json::json!(deletions));
                                            }
                                        }

                                        // Write updated session
                                        let session_file = Path::new(&dir).join("session")
                                            .join(session["projectID"].as_str().unwrap())
                                            .join(format!("{}.json", session["id"].as_str().unwrap()));
                                        fs::write(&session_file, serde_json::to_string_pretty(&session)?)?;
                                    }
                                }
                            }
                        }
                    }
                    Ok(())
                })
            }),
        ];
    }

    lazy_static::lazy_static! {
        static ref STATE: Mutex<Option<String>> = Mutex::new(None);
    }

    async fn get_state_dir() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let mut state = STATE.lock().await;
        if let Some(ref dir) = *state {
            return Ok(dir.clone());
        }

        let dir = Global::path_data().join("storage").to_string_lossy().to_string();
        let migration_file = Path::new(&dir).join("migration");

        let current_migration = if migration_file.exists() {
            fs::read_to_string(&migration_file)?
                .trim()
                .parse::<usize>()
                .unwrap_or(0)
        } else {
            0
        };

        for (index, migration) in MIGRATIONS.iter().enumerate().skip(current_migration) {
            LOG.info("running migration", serde_json::json!({"index": index}));
            if let Err(e) = migration(dir.clone()).await {
                LOG.error("failed to run migration", serde_json::json!({"index": index, "error": e.to_string()}));
            }
            fs::write(&migration_file, (index + 1).to_string())?;
        }

        *state = Some(dir.clone());
        Ok(dir)
    }

    pub async fn remove(key: &[&str]) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let dir = get_state_dir().await?;
        let target = Path::new(&dir).join(key.iter().collect::<PathBuf>()).with_extension("json");
        with_error_handling(async move {
            let _ = fs::remove_file(&target);
            Ok(())
        }).await
    }

    pub async fn read<T: serde::de::DeserializeOwned>(key: &[&str]) -> Result<T, Box<dyn std::error::Error + Send + Sync>> {
        let dir = get_state_dir().await?;
        let target = Path::new(&dir).join(key.iter().collect::<PathBuf>()).with_extension("json");
        with_error_handling(async move {
            let _lock = Lock::read(target.to_string_lossy().to_string()).await?;
            let content = fs::read_to_string(&target)?;
            let result: T = serde_json::from_str(&content)?;
            Ok(result)
        }).await
    }

    pub async fn update<T, F>(key: &[&str], mut updater: F) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned,
        F: FnMut(&mut T),
    {
        let dir = get_state_dir().await?;
        let target = Path::new(&dir).join(key.iter().collect::<PathBuf>()).with_extension("json");
        with_error_handling(async move {
            let _lock = Lock::write(target.to_string_lossy().to_string()).await?;
            let content = fs::read_to_string(&target)?;
            let mut value: T = serde_json::from_str(&content)?;
            updater(&mut value);
            fs::write(&target, serde_json::to_string_pretty(&value)?)?;
            Ok(value)
        }).await
    }

    pub async fn write<T: serde::Serialize>(key: &[&str], content: &T) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let dir = get_state_dir().await?;
        let target = Path::new(&dir).join(key.iter().collect::<PathBuf>()).with_extension("json");
        with_error_handling(async move {
            let _lock = Lock::write(target.to_string_lossy().to_string()).await?;
            fs::write(&target, serde_json::to_string_pretty(content)?)?;
            Ok(())
        }).await
    }

    async fn with_error_handling<T, F>(body: F) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        F: std::future::Future<Output = Result<T, Box<dyn std::error::Error + Send + Sync>>>,
    {
        match body.await {
            Ok(result) => Ok(result),
            Err(e) => {
                // Check if it's a "file not found" error
                if let Some(io_err) = e.downcast_ref::<std::io::Error>() {
                    if io_err.kind() == std::io::ErrorKind::NotFound {
                        return Err(NotFoundError {
                            message: format!("Resource not found: {}", io_err),
                        }.into());
                    }
                }
                Err(e)
            }
        }
    }

    pub async fn list(prefix: &[&str]) -> Result<Vec<Vec<String>>, Box<dyn std::error::Error + Send + Sync>> {
        let dir = get_state_dir().await?;
        let search_dir = Path::new(&dir).join(prefix.iter().collect::<PathBuf>());

        if !search_dir.exists() {
            return Ok(vec![]);
        }

        let mut results = vec![];

        for entry in WalkDir::new(&search_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            if let Some(ext) = entry.path().extension() {
                if ext == "json" {
                    if let Ok(relative) = entry.path().strip_prefix(&search_dir) {
                        let mut key_parts: Vec<String> = prefix.iter().map(|s| s.to_string()).collect();
                        for component in relative.components() {
                            if let std::path::Component::Normal(name) = component {
                                if let Some(name_str) = name.to_str() {
                                    // Remove .json extension
                                    if let Some(name_without_ext) = name_str.strip_suffix(".json") {
                                        key_parts.push(name_without_ext.to_string());
                                    }
                                }
                            }
                        }
                        results.push(key_parts);
                    }
                }
            }
        }

        results.sort();
        Ok(results)
    }
}
