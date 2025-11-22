#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = CodeGenerationIntegrationConfig::default();
        assert!(config.enable_auto_extraction);
        assert!(config.enable_error_recovery);
        assert_eq!(config.batch_size, 100);
        assert!(config.enable_incremental);
    }

    #[test]
    fn test_generated_code_info_creation() {
        let info = GeneratedCodeInfo {
            code: "class User {}".to_string(),
            language: "typescript".to_string(),
            source_file: "user.ts".to_string(),
            generated_at: Utc::now(),
            generation_context: "nestjs-boilerplate".to_string(),
        };

        assert_eq!(info.language, "typescript");
        assert_eq!(info.source_file, "user.ts");
    }

    #[test]
    fn test_generation_result_creation() {
        let result = CodeGenerationWithPatternsResult {
            success: true,
            code: "class User {}".to_string(),
            patterns_extracted: 5,
            timestamp: Utc::now(),
            error: None,
        };

        assert!(result.success);
        assert_eq!(result.patterns_extracted, 5);
        assert!(result.error.is_none());
    }
}

