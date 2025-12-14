#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disagreement_creation() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::High,
        );

        assert_eq!(disagreement.id, "dis-1");
        assert_eq!(disagreement.request_id, "req-1");
        assert_eq!(disagreement.severity, DisagreementSeverity::High);
        assert_eq!(disagreement.resolution_status, ResolutionStatus::Pending);
    }

    #[test]
    fn test_disagreement_approve() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::High,
        )
        .approve("Use AI recommendation".to_string());

        assert_eq!(disagreement.resolution_status, ResolutionStatus::Approved);
        assert_eq!(
            disagreement.developer_decision,
            Some("Use AI recommendation".to_string())
        );
    }

    #[test]
    fn test_disagreement_reject() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::High,
        )
        .reject("Use automation result".to_string());

        assert_eq!(disagreement.resolution_status, ResolutionStatus::Rejected);
        assert_eq!(
            disagreement.developer_decision,
            Some("Use automation result".to_string())
        );
    }

    #[test]
    fn test_disagreement_escalate() {
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::Critical,
        )
        .escalate();

        assert_eq!(disagreement.resolution_status, ResolutionStatus::Escalated);
    }

    #[test]
    fn test_detector_identical_strings() {
        let detector = DefaultDisagreementDetector::new();
        let result = detector.detect_disagreement("req-1", "same content", "same content");

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_detector_similar_strings() {
        let detector = DefaultDisagreementDetector::new();
        let result = detector.detect_disagreement(
            "req-1",
            "The quick brown fox jumps over the lazy dog",
            "The quick brown fox jumps over the lazy dog",
        );

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_detector_different_strings() {
        let detector = DefaultDisagreementDetector::new();
        let result = detector.detect_disagreement(
            "req-1",
            "AI recommendation: use approach A",
            "Automation result: use approach B",
        );

        assert!(result.is_ok());
        let disagreement = result.unwrap();
        assert!(disagreement.is_some());
        let dis = disagreement.unwrap();
        assert_eq!(dis.request_id, "req-1");
        assert!(!dis.id.is_empty());
    }

    #[test]
    fn test_detector_severity_classification() {
        let detector = DefaultDisagreementDetector::new();

        let critical = detector.classify_severity("critical error in code generation");
        assert_eq!(critical, DisagreementSeverity::Critical);

        let high = detector.classify_severity("warning: significant difference detected");
        assert_eq!(high, DisagreementSeverity::High);

        let medium = detector.classify_severity("minor formatting difference");
        assert_eq!(medium, DisagreementSeverity::Medium);

        let small = detector.classify_severity("small variation in output");
        assert_eq!(small, DisagreementSeverity::Medium);

        let low = detector.classify_severity("some other difference");
        assert_eq!(low, DisagreementSeverity::Low);
    }

    #[test]
    fn test_escalator_escalate_to_developer() {
        let escalator = DefaultDisagreementEscalator::new();
        let disagreement = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI recommendation".to_string(),
            "Automation result".to_string(),
            "Different approach".to_string(),
            DisagreementSeverity::Critical,
        );

        let result = escalator.escalate_to_developer(&disagreement);
        assert!(result.is_ok());

        let log = escalator.get_escalation_log().unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].id, "dis-1");
    }

    #[test]
    fn test_escalator_requires_escalation() {
        let escalator = DefaultDisagreementEscalator::new();

        let critical = Disagreement::new(
            "dis-1".to_string(),
            "req-1".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::Critical,
        );
        assert!(escalator.requires_escalation(&critical));

        let high = Disagreement::new(
            "dis-2".to_string(),
            "req-2".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::High,
        );
        assert!(escalator.requires_escalation(&high));

        let medium = Disagreement::new(
            "dis-3".to_string(),
            "req-3".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::Medium,
        );
        assert!(!escalator.requires_escalation(&medium));

        let low = Disagreement::new(
            "dis-4".to_string(),
            "req-4".to_string(),
            "AI".to_string(),
            "Auto".to_string(),
            "diff".to_string(),
            DisagreementSeverity::Low,
        );
        assert!(!escalator.requires_escalation(&low));
    }

    #[test]
    fn test_detector_levenshtein_distance() {
        let detector = DefaultDisagreementDetector::new();

        let distance = detector.levenshtein_distance("kitten", "sitting");
        assert_eq!(distance, 3);

        let distance = detector.levenshtein_distance("", "abc");
        assert_eq!(distance, 3);

        let distance = detector.levenshtein_distance("abc", "");
        assert_eq!(distance, 3);

        let distance = detector.levenshtein_distance("abc", "abc");
        assert_eq!(distance, 0);
    }

    #[test]
    fn test_detector_similarity_calculation() {
        let detector = DefaultDisagreementDetector::new();

        let similarity = detector.calculate_similarity("hello", "hello");
        assert_eq!(similarity, 1.0);

        let similarity = detector.calculate_similarity("", "");
        assert_eq!(similarity, 1.0);

        let similarity = detector.calculate_similarity("abc", "");
        assert_eq!(similarity, 0.0);

        let similarity = detector.calculate_similarity("", "abc");
        assert_eq!(similarity, 0.0);
    }
}

