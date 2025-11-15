use std::sync::Arc;

use crate::domain::entities::{{Entity1}};
use crate::domain::repositories::{{Repository1}};

/// {{ServiceName}} domain service
/// 
/// Encapsulates domain logic that doesn't naturally fit within a single entity.
/// This service is stateless and contains business rules.
pub struct {{ServiceName}} {
    {{repository1}}: Arc<dyn {{Repository1}}>,
}

impl {{ServiceName}} {
    /// Creates a new {{ServiceName}}
    pub fn new({{repository1}}: Arc<dyn {{Repository1}}>) -> Self {
        Self { {{repository1}} }
    }

    /// Example domain operation
    /// 
    /// Performs a domain-specific operation involving business logic.
    pub async fn perform_operation(&self, {{entity1}}: &mut {{Entity1}}) -> Result<(), String> {
        // Validate business rules
        self.validate_business_rules({{entity1}})?;

        // Perform domain logic
        // Add your business logic here

        // Persist changes if needed
        self.{{repository1}}.save({{entity1}}).await?;

        Ok(())
    }

    /// Validates business rules
    fn validate_business_rules(&self, {{entity1}}: &{{Entity1}}) -> Result<(), String> {
        // Add validation logic here
        Ok(())
    }

    // Add more domain operations here
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_perform_operation() {
        // Add tests here
    }
}
