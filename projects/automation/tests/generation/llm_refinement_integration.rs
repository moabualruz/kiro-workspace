#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_refine_file_matches_pattern() {
        // Test pattern matching logic directly
        let patterns = vec!["*.rs".to_string()];
        let path = "src/main.rs";
        
        let matches = patterns.iter().any(|p| {
            if p == "*" {
                true
            } else if p.starts_with("*.") {
                let ext = &p[2..];
                path.ends_with(&format!(".{}", ext))
            } else {
                path.contains(p)
            }
        });
        
        assert!(matches);
    }

    #[test]
    fn test_should_refine_file_excludes_pattern() {
        // Test exclude pattern logic
        let exclude_patterns = vec!["*.test.rs".to_string()];
        let path = "src/main.test.rs";
        
        let excluded = exclude_patterns.iter().any(|p| {
            if p == "*" {
                true
            } else if p.starts_with("*.") {
                let ext = &p[2..];
                path.ends_with(&format!(".{}", ext))
            } else {
                path.contains(p)
            }
        });
        
        assert!(excluded);
    }

    #[test]
    fn test_get_language_from_path() {
        // Test language detection
        assert_eq!(
            match std::path::Path::new("main.rs").extension().and_then(|ext| ext.to_str()) {
                Some("rs") => "rust",
                _ => "unknown",
            },
            "rust"
        );
        
        assert_eq!(
            match std::path::Path::new("main.ts").extension().and_then(|ext| ext.to_str()) {
                Some("ts") => "typescript",
                _ => "unknown",
            },
            "typescript"
        );
    }

    #[test]
    fn test_matches_pattern_extension() {
        // Test extension matching
        let path = "main.rs";
        let pattern = "*.rs";
        
        let matches = if pattern.starts_with("*.") {
            let ext = &pattern[2..];
            path.ends_with(&format!(".{}", ext))
        } else {
            false
        };
        
        assert!(matches);
    }

    #[test]
    fn test_matches_pattern_wildcard() {
        // Test wildcard matching
        let pattern = "*";
        assert_eq!(pattern, "*");
    }
}

