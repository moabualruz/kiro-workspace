#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_analyzer::PatternType;

    #[test]
    fn test_trigger_on_extraction_completed() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 1);
        assert_eq!(stats.total_patterns, 1);
        assert_eq!(stats.high_confidence_patterns, 1);
        assert_eq!(stats.proposals_generated, 1);
    }

    #[test]
    fn test_trigger_manual_event() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::Manual {
            patterns: patterns.clone(),
        };

        let (proposals, _stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 1);
    }

    #[test]
    fn test_filter_low_confidence_patterns() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.5, // Low confidence
            vec!["project1".to_string()], // Only 1 project
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 0);
        assert_eq!(stats.high_confidence_patterns, 0);
    }

    #[test]
    fn test_filter_insufficient_projects() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string()], // Only 1 project (need 3+)
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 0);
        assert_eq!(stats.high_confidence_patterns, 0);
    }

    #[test]
    fn test_get_statistics() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        trigger.trigger_on_extraction_completion(event).unwrap();

        let stats = trigger.get_statistics().unwrap();
        assert_eq!(stats.total_patterns, 1);
        assert_eq!(stats.proposals_generated, 1);
    }

    #[test]
    fn test_reset_statistics() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![Pattern::new(
            PatternType::Naming,
            "camelCase",
            "Use camelCase for variable names",
            0.85,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "let myVariable = 42;",
        )];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 1,
        };

        trigger.trigger_on_extraction_completion(event).unwrap();
        trigger.reset_statistics().unwrap();

        let stats = trigger.get_statistics().unwrap();
        assert_eq!(stats.total_patterns, 0);
        assert_eq!(stats.proposals_generated, 0);
    }

    #[test]
    fn test_multiple_patterns() {
        let trigger = DefaultProposalGenerationTrigger::new();

        let patterns = vec![
            Pattern::new(
                PatternType::Naming,
                "camelCase",
                "Use camelCase for variable names",
                0.85,
                vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
                "let myVariable = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "snake_case",
                "Use snake_case for constants",
                0.82,
                vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
                "const MY_CONSTANT = 42;",
            ),
            Pattern::new(
                PatternType::Naming,
                "PascalCase",
                "Use PascalCase for classes",
                0.5, // Low confidence
                vec!["project1".to_string()],
                "class MyClass {}",
            ),
        ];

        let event = TriggerEvent::PatternExtractionCompleted {
            patterns: patterns.clone(),
            pattern_count: 3,
        };

        let (proposals, stats) = trigger.trigger_on_extraction_completion(event).unwrap();

        assert_eq!(proposals.len(), 2); // Only 2 high-confidence patterns
        assert_eq!(stats.total_patterns, 3);
        assert_eq!(stats.high_confidence_patterns, 2);
    }
}

