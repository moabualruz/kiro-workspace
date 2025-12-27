// FileTime - File read time tracking and write locking
// Translated from: packages/opencode/src/file/time.ts

use std::collections::HashMap;
use std::sync::Arc;
use std::time::SystemTime;
use tokio::sync::Mutex;

use crate::project::instance::Instance;
use crate::util::log::Log;

pub mod file_time {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("file.time");
    }

    /// State for tracking file read times and write locks per session
    /// Per-session read times plus per-file write locks.
    /// All tools that overwrite existing files should run their
    /// assert/read/write/update sequence inside with_lock(filepath, ...)
    /// so concurrent writes to the same file are serialized.
    #[derive(Debug)]
    pub struct FileTimeState {
        /// Map of session_id -> (file_path -> read_time)
        read: HashMap<String, HashMap<String, Option<SystemTime>>>,
        /// Map of file_path -> lock for serializing writes
        locks: HashMap<String, Arc<Mutex<()>>>,
    }

    impl FileTimeState {
        pub fn new() -> Self {
            FileTimeState {
                read: HashMap::new(),
                locks: HashMap::new(),
            }
        }
    }

    impl Default for FileTimeState {
        fn default() -> Self {
            Self::new()
        }
    }

    lazy_static::lazy_static! {
        static ref STATE: Mutex<FileTimeState> = Mutex::new(FileTimeState::new());
    }

    /// Record that a file was read in a session
    ///
    /// # Arguments
    /// * `session_id` - The session ID
    /// * `file` - The file path that was read
    pub async fn read(session_id: &str, file: &str) {
        LOG.info("read", serde_json::json!({
            "sessionID": session_id,
            "file": file
        }));

        let mut state = STATE.lock().await;
        let session_reads = state.read.entry(session_id.to_string()).or_insert_with(HashMap::new);
        session_reads.insert(file.to_string(), Some(SystemTime::now()));
    }

    /// Get the last read time for a file in a session
    ///
    /// # Arguments
    /// * `session_id` - The session ID
    /// * `file` - The file path
    ///
    /// # Returns
    /// The last read time, or None if never read
    pub async fn get(session_id: &str, file: &str) -> Option<SystemTime> {
        let state = STATE.lock().await;
        let session_reads = state.read.get(session_id)?;
        session_reads.get(file).copied().flatten()
    }

    /// Execute a function while holding a lock on the filepath.
    /// This serializes concurrent writes to the same file.
    ///
    /// # Arguments
    /// * `filepath` - The file path to lock
    /// * `f` - The async function to execute while holding the lock
    ///
    /// # Returns
    /// The result of the function
    pub async fn with_lock<F, Fut, T>(
        filepath: &str,
        f: F,
    ) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<T, Box<dyn std::error::Error + Send + Sync>>>,
    {
        // Get or create the lock for this filepath
        let lock = {
            let mut state = STATE.lock().await;
            state
                .locks
                .entry(filepath.to_string())
                .or_insert_with(|| Arc::new(Mutex::new(())))
                .clone()
        };

        // Hold the file lock while executing
        let _guard = lock.lock().await;
        f().await
    }

    /// Assert that a file can be written to (was read and hasn't been modified)
    ///
    /// # Arguments
    /// * `session_id` - The session ID
    /// * `filepath` - The file path to check
    ///
    /// # Errors
    /// Returns an error if:
    /// - The file was never read in this session
    /// - The file has been modified since it was last read
    pub async fn assert(
        session_id: &str,
        filepath: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let time = get(session_id, filepath).await;

        if time.is_none() {
            return Err(format!(
                "You must read the file {} before overwriting it. Use the Read tool first",
                filepath
            )
            .into());
        }

        let read_time = time.unwrap();

        // Get file modification time
        let metadata = std::fs::metadata(filepath)?;
        let modified_time = metadata.modified()?;

        if modified_time > read_time {
            // Format times for error message
            let modified_str = format!("{:?}", modified_time);
            let read_str = format!("{:?}", read_time);

            return Err(format!(
                "File {} has been modified since it was last read.\nLast modification: {}\nLast read: {}\n\nPlease read the file again before modifying it.",
                filepath,
                modified_str,
                read_str
            )
            .into());
        }

        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[tokio::test]
        async fn test_read_and_get() {
            let session_id = "test-session-1";
            let file = "/tmp/test-file.txt";

            // Initially no read time
            assert!(get(session_id, file).await.is_none());

            // After read, should have a time
            read(session_id, file).await;
            assert!(get(session_id, file).await.is_some());
        }

        #[tokio::test]
        async fn test_different_sessions() {
            let session1 = "session-a";
            let session2 = "session-b";
            let file = "/tmp/shared-file.txt";

            read(session1, file).await;

            // Session 1 should have read time
            assert!(get(session1, file).await.is_some());
            // Session 2 should not
            assert!(get(session2, file).await.is_none());
        }

        #[tokio::test]
        async fn test_with_lock() {
            let filepath = "/tmp/locked-file.txt";

            let result = with_lock(filepath, || async {
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(42)
            })
            .await;

            assert_eq!(result.unwrap(), 42);
        }
    }
}

// Re-export at module level for convenience
pub use file_time::*;
