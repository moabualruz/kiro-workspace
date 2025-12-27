// FileIgnore - File ignore patterns and matching
// Translated from: packages/opencode/src/file/ignore.ts

use std::collections::HashSet;
use std::path::MAIN_SEPARATOR;

pub mod file_ignore {
    use super::*;

    lazy_static::lazy_static! {
        /// Set of folder names that should be ignored
        pub static ref FOLDERS: HashSet<&'static str> = {
            let mut set = HashSet::new();
            set.insert("node_modules");
            set.insert("bower_components");
            set.insert(".pnpm-store");
            set.insert("vendor");
            set.insert(".npm");
            set.insert("dist");
            set.insert("build");
            set.insert("out");
            set.insert(".next");
            set.insert("target");
            set.insert("bin");
            set.insert("obj");
            set.insert(".git");
            set.insert(".svn");
            set.insert(".hg");
            set.insert(".vscode");
            set.insert(".idea");
            set.insert(".turbo");
            set.insert(".output");
            set.insert("desktop");
            set.insert(".sst");
            set.insert(".cache");
            set.insert(".webkit-cache");
            set.insert("__pycache__");
            set.insert(".pytest_cache");
            set.insert("mypy_cache");
            set.insert(".history");
            set.insert(".gradle");
            set
        };

        /// File glob patterns that should be ignored
        pub static ref FILES: Vec<&'static str> = vec![
            "**/*.swp",
            "**/*.swo",
            "**/*.pyc",
            // OS
            "**/.DS_Store",
            "**/Thumbs.db",
            // Logs & temp
            "**/logs/**",
            "**/tmp/**",
            "**/temp/**",
            "**/*.log",
            // Coverage/test outputs
            "**/coverage/**",
            "**/.nyc_output/**",
        ];
    }

    /// Combined patterns (files + folders) for use in external tools
    pub fn patterns() -> Vec<String> {
        let mut result = Vec::new();
        result.extend(FILES.iter().map(|s| s.to_string()));
        result.extend(FOLDERS.iter().map(|s| s.to_string()));
        result
    }

    /// Match options for file ignore matching
    pub struct MatchOptions {
        /// Extra glob patterns to match against
        pub extra: Option<Vec<glob::Pattern>>,
        /// Whitelist glob patterns - if matched, file is NOT ignored
        pub whitelist: Option<Vec<glob::Pattern>>,
    }

    impl Default for MatchOptions {
        fn default() -> Self {
            Self {
                extra: None,
                whitelist: None,
            }
        }
    }

    /// Check if a filepath should be ignored
    ///
    /// # Arguments
    /// * `filepath` - The file path to check
    /// * `opts` - Optional match options with extra patterns and whitelist
    ///
    /// # Returns
    /// * `true` if the file should be ignored
    /// * `false` if the file should NOT be ignored
    pub fn matches(filepath: &str, opts: Option<MatchOptions>) -> bool {
        let opts = opts.unwrap_or_default();

        // Check whitelist first - if whitelisted, don't ignore
        if let Some(ref whitelist) = opts.whitelist {
            for pattern in whitelist {
                if pattern.matches(filepath) {
                    return false;
                }
            }
        }

        // Check folder names in path
        let separator = MAIN_SEPARATOR.to_string();
        let parts: Vec<&str> = filepath.split(&separator).collect();
        // Also handle forward slashes for cross-platform compatibility
        let parts: Vec<&str> = if separator != "/" {
            filepath.split('/').flat_map(|p| p.split(&separator)).collect()
        } else {
            parts
        };

        for part in &parts {
            if FOLDERS.contains(*part) {
                return true;
            }
        }

        // Check file glob patterns
        for pattern_str in FILES.iter() {
            if let Ok(pattern) = glob::Pattern::new(pattern_str) {
                if pattern.matches(filepath) {
                    return true;
                }
            }
        }

        // Check extra patterns
        if let Some(ref extra) = opts.extra {
            for pattern in extra {
                if pattern.matches(filepath) {
                    return true;
                }
            }
        }

        false
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_matches_folder() {
            assert!(matches("node_modules/package/index.js", None));
            assert!(matches("src/node_modules/file.ts", None));
            assert!(matches(".git/config", None));
        }

        #[test]
        fn test_matches_file_pattern() {
            assert!(matches("src/file.swp", None));
            assert!(matches("test.log", None));
            assert!(matches("coverage/report.html", None));
        }

        #[test]
        fn test_no_match() {
            assert!(!matches("src/index.ts", None));
            assert!(!matches("package.json", None));
        }

        #[test]
        fn test_whitelist() {
            let opts = MatchOptions {
                whitelist: Some(vec![glob::Pattern::new("node_modules/important/**").unwrap()]),
                extra: None,
            };
            // Normally would be ignored, but whitelisted
            assert!(!matches("node_modules/important/file.js", Some(opts)));
        }

        #[test]
        fn test_extra_patterns() {
            let opts = MatchOptions {
                extra: Some(vec![glob::Pattern::new("**/*.custom").unwrap()]),
                whitelist: None,
            };
            assert!(matches("src/file.custom", Some(opts)));
        }

        #[test]
        fn test_patterns_function() {
            let pats = patterns();
            assert!(!pats.is_empty());
            assert!(pats.contains(&"**/*.swp".to_string()));
            assert!(pats.contains(&"node_modules".to_string()));
        }
    }
}

// Re-export at module level for convenience
pub use file_ignore::*;
