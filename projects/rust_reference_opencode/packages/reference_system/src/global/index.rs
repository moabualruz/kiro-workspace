//! Global module - Application paths and cache management
//!
//! Translated from: packages/opencode/src/global/index.ts

use std::path::PathBuf;
use std::fs;

/// Global namespace - manages application paths and cache
pub mod global {
    use super::*;

    const APP: &str = "opencode";
    const CACHE_VERSION: &str = "14";

    lazy_static::lazy_static! {
        pub static ref PATH: GlobalPaths = {
            // Use standard directories (simplified - would use directories crate)
            let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
            let data_dir = home_dir.join(".local").join("share").join(APP);
            let config_dir = home_dir.join(".config").join(APP);
            let cache_dir = home_dir.join(".cache").join(APP);
            let state_dir = data_dir.clone(); // Fallback for systems without XDG_STATE_DIR

            // Create directories
            let _ = fs::create_dir_all(&data_dir);
            let _ = fs::create_dir_all(&config_dir);
            let _ = fs::create_dir_all(&state_dir);
            let _ = fs::create_dir_all(data_dir.join("log"));
            let _ = fs::create_dir_all(data_dir.join("bin"));

            GlobalPaths {
                home: home_dir,
                data: data_dir,
                bin: data_dir.join("bin"),
                log: data_dir.join("log"),
                cache: cache_dir,
                config: config_dir,
                state: state_dir,
            }
        };
    }

    #[derive(Debug, Clone)]
    pub struct GlobalPaths {
        pub home: PathBuf,
        pub data: PathBuf,
        pub bin: PathBuf,
        pub log: PathBuf,
        pub cache: PathBuf,
        pub config: PathBuf,
        pub state: PathBuf,
    }

    impl GlobalPaths {
        pub fn data() -> &'static PathBuf {
            &PATH.data
        }

        pub fn bin() -> &'static PathBuf {
            &PATH.bin
        }

        pub fn log() -> &'static PathBuf {
            &PATH.log
        }

        pub fn cache() -> &'static PathBuf {
            &PATH.cache
        }

        pub fn config() -> &'static PathBuf {
            &PATH.config
        }

        pub fn state() -> &'static PathBuf {
            &PATH.state
        }

        pub fn home() -> &'static PathBuf {
            &PATH.home
        }
    }

    /// Initialize cache version check and cleanup
    fn init_cache_version() {
        let version_file = PATH.cache.join("version");
        let current_version = fs::read_to_string(&version_file)
            .unwrap_or_else(|_| "0".to_string());

        if current_version.trim() != CACHE_VERSION {
            // Clear old cache
            if PATH.cache.exists() {
                let _ = fs::remove_dir_all(&*PATH.cache);
                let _ = fs::create_dir_all(&*PATH.cache);
            }

            // Write new version
            let _ = fs::write(version_file, CACHE_VERSION);
        }
    }

    /// Initialize global state on module load
    #[ctor::ctor]
    fn init() {
        init_cache_version();
    }
}

// Re-export main types and functions
pub use global::*;