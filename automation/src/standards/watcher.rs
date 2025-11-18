use anyhow::Result;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

/// File system watcher for standards files
pub struct StandardsFileWatcher {
    paths: Vec<PathBuf>,
    tx: Option<mpsc::Sender<WatchEvent>>,
}

#[derive(Debug, Clone)]
pub enum WatchEvent {
    FileChanged(PathBuf),
    FileCreated(PathBuf),
    FileDeleted(PathBuf),
}

impl StandardsFileWatcher {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self { paths, tx: None }
    }

    /// Start watching for file changes
    pub fn start_watching(&mut self) -> Result<mpsc::Receiver<WatchEvent>> {
        let (tx, rx) = mpsc::channel();
        self.tx = Some(tx.clone());

        let paths = self.paths.clone();
        thread::spawn(move || {
            Self::watch_loop(paths, tx);
        });

        Ok(rx)
    }

    /// Watch loop that monitors file changes
    fn watch_loop(paths: Vec<PathBuf>, tx: mpsc::Sender<WatchEvent>) {
        // Simple polling-based watcher for cross-platform compatibility
        let mut last_modified: std::collections::HashMap<PathBuf, std::time::SystemTime> =
            std::collections::HashMap::new();

        loop {
            for path in &paths {
                if path.exists() {
                    Self::check_directory(path, &mut last_modified, &tx);
                }
            }

            thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    /// Check a directory for file changes
    fn check_directory(
        dir: &Path,
        last_modified: &mut std::collections::HashMap<PathBuf, std::time::SystemTime>,
        tx: &mpsc::Sender<WatchEvent>,
    ) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();

                if path.is_file() && Self::is_standards_file(&path) {
                    if let Ok(metadata) = path.metadata() {
                        if let Ok(modified) = metadata.modified() {
                            let last = last_modified.get(&path).copied();

                            if let Some(last_time) = last {
                                if modified > last_time {
                                    let _ = tx.send(WatchEvent::FileChanged(path.clone()));
                                }
                            } else {
                                let _ = tx.send(WatchEvent::FileCreated(path.clone()));
                            }

                            last_modified.insert(path, modified);
                        }
                    }
                } else if path.is_dir() {
                    Self::check_directory(&path, last_modified, tx);
                }
            }
        }

        // Check for deleted files
        let mut deleted = Vec::new();
        for (path, _) in last_modified.iter() {
            if !path.exists() {
                deleted.push(path.clone());
                let _ = tx.send(WatchEvent::FileDeleted(path.clone()));
            }
        }

        for path in deleted {
            last_modified.remove(&path);
        }
    }

    /// Check if a file is a standards file
    fn is_standards_file(path: &Path) -> bool {
        if let Some(name) = path.file_name() {
            let name_str = name.to_string_lossy();
            name_str.ends_with(".md")
                || name_str.ends_with(".yaml")
                || name_str.ends_with(".yml")
                || name_str.ends_with(".toml")
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_standards_file() {
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.md"
        )));
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.yaml"
        )));
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.yml"
        )));
        assert!(StandardsFileWatcher::is_standards_file(Path::new(
            "test.toml"
        )));
        assert!(!StandardsFileWatcher::is_standards_file(Path::new(
            "test.txt"
        )));
        assert!(!StandardsFileWatcher::is_standards_file(Path::new(
            "test.rs"
        )));
    }
}
