#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{
        DefaultStandardsEnforcer, InMemoryAuditor, InMemoryStandardsRegistry, EnforcementConfig,
    };
    use std::sync::Arc;

    #[test]
    fn test_middleware_creation() {
        let _registry = Arc::new(InMemoryStandardsRegistry::new());
        let validator = Arc::new(crate::standards::BasicStandardsValidator::new());
        let config = EnforcementConfig::new();
        let enforcer = Arc::new(DefaultStandardsEnforcer::new(config));
        let auditor = Arc::new(InMemoryAuditor::new());

        let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

        let correlation_id = middleware.pre_generation_hook("test-project", "typescript");
        assert!(correlation_id.is_ok());
    }

    #[test]
    fn test_get_correlation_id() {
        let _registry = Arc::new(InMemoryStandardsRegistry::new());
        let validator = Arc::new(crate::standards::BasicStandardsValidator::new());
        let config = EnforcementConfig::new();
        let enforcer = Arc::new(DefaultStandardsEnforcer::new(config));
        let auditor = Arc::new(InMemoryAuditor::new());

        let middleware = StandardsEnforcementMiddleware::new(validator, enforcer, auditor);

        let id1 = middleware.get_correlation_id();
        let id2 = middleware.get_correlation_id();

        assert_ne!(id1, id2);
    }
}

