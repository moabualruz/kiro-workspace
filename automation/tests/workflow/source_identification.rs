#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_source_identification_creation() {
        let identification = SourceIdentification::new(
            "issue-001".to_string(),
            SourceType::Template,
            "templates/service.template.rs".to_string(),
            "1.0.0".to_string(),
            0.95,
            "Pattern Matching".to_string(),
            "analyzer@example.com".to_string(),
        );

        assert_eq!(identification.issue_id, "issue-001");
        assert_eq!(identification.source_type, SourceType::Template);
        assert!(!identification.verified);
    }

    #[test]
    fn test_source_identification_verification() {
        let identification = SourceIdentification::new(
            "issue-001".to_string(),
            SourceType::Template,
            "templates/service.template.rs".to_string(),
            "1.0.0".to_string(),
            0.95,
            "Pattern Matching".to_string(),
            "analyzer@example.com".to_string(),
        )
        .mark_verified();

        assert!(identification.verified);
    }

    #[test]
    fn test_identification_engine() {
        let mut engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/service.template.rs".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["pub struct Service".to_string()],
        };

        engine.register_template(template);

        let code_pattern = "pub struct Service { }".to_string();
        let result = engine.identify_source(
            "issue-001".to_string(),
            code_pattern,
            "analyzer@example.com".to_string(),
        );

        assert!(result.is_ok());
        let identification = result.unwrap();
        assert_eq!(identification.source_type, SourceType::Template);
    }

    #[test]
    fn test_identification_candidates() {
        let mut engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/service.template.rs".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["pub struct Service".to_string()],
        };

        engine.register_template(template);

        let code_pattern = "pub struct Service { }".to_string();
        let candidates = engine.get_candidates(code_pattern);

        assert!(!candidates.is_empty());
        assert_eq!(candidates[0].source_type, SourceType::Template);
    }

    #[test]
    fn test_identification_statistics() {
        let mut engine = SourceIdentificationEngine::new();

        let template = TemplateInfo {
            path: "templates/service.template.rs".to_string(),
            version: "1.0.0".to_string(),
            content_hash: "abc123".to_string(),
            patterns: vec!["pub struct Service".to_string()],
        };

        engine.register_template(template);

        for i in 0..3 {
            let code_pattern = "pub struct Service { }".to_string();
            let _ = engine.identify_source(
                format!("issue-{:03}", i),
                code_pattern,
                "analyzer@example.com".to_string(),
            );
        }

        let stats = engine.statistics();
        assert_eq!(stats.total_identifications, 3);
    }
}

