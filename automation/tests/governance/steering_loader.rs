#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_steering_rule_loader_creation() {
        let loader = SteeringRuleLoader::new(PathBuf::from("/tmp"));
        assert_eq!(loader.workspace_path, PathBuf::from("/tmp"));
    }

    #[test]
    fn test_glob_pattern_matching() {
        let loader = SteeringRuleLoader::new(PathBuf::from("/tmp"));

        assert!(loader.matches_glob_pattern("*.ts", "file.ts"));
        assert!(!loader.matches_glob_pattern("*.ts", "file.js"));
        assert!(loader.matches_glob_pattern("src/**/*.ts", "src/components/button.ts"));
    }

    #[test]
    fn test_parse_file_content() {
        let loader = SteeringRuleLoader::new(PathBuf::from("/tmp"));

        let content = r#"---
title: Test
description: Test rule
version: 1.0.0
author: test
created: 2024-01-01T00:00:00Z
updated: 2024-01-01T00:00:00Z
---

# Test Content
"#;

        let (fm, md) = loader.parse_file_content(content).unwrap();
        assert!(fm.contains("title: Test"));
        assert!(md.contains("# Test Content"));
    }
}

