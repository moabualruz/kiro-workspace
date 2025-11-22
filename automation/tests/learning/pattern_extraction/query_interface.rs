#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_extraction::fixtures::*;

    #[tokio::test]
    async fn test_query_interface_creation() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        // Verify interface is created successfully
        let stats = interface.get_pattern_statistics().await;
        assert!(stats.is_ok());
    }

    #[tokio::test]
    async fn test_query_by_type() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface
            .query_patterns_by_type(PatternType::Naming)
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_query_by_confidence() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.query_patterns_by_confidence(0.8).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_high_confidence_patterns() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_high_confidence_patterns().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_recent_patterns() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_recent_patterns(24).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_pattern_statistics() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_pattern_statistics().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_patterns_grouped_by_type() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_patterns_grouped_by_type().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_trending_patterns() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_trending_patterns(10).await;
        assert!(result.is_ok());
    }
}

