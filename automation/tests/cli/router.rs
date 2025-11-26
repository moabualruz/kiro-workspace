#[cfg(test)]
mod tests {
    use super::*;
    use workspace_tools::infrastructure::di::ServiceContainerFactory;
    use std::sync::Arc;

    #[test]
    fn test_router_creation() {
        // Create a DI container with default implementations
        let container = Arc::new(ServiceContainerFactory::create_default().unwrap());
        
        // Create router with the container
        let router = workspace_tools::cli::CommandRouter::new(container);
        
        // Verify router was created successfully
        assert!(std::mem::size_of_val(&router) > 0); // Router now contains Arc<ServiceContainer>
    }
}

