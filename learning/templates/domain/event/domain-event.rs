use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Base trait for domain events
pub trait DomainEvent: Send + Sync {
    fn event_type(&self) -> &str;
    fn occurred_at(&self) -> DateTime<Utc>;
}

/// {{EventName}} domain event
/// 
/// Represents that {{event_name}} occurred in the domain.
/// This event is immutable and contains all relevant context.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{EventName}} {
    pub {{property1}}: {{property1Type}},
    pub {{property2}}: {{property2Type}},
    pub occurred_at: DateTime<Utc>,
}

impl {{EventName}} {
    /// Creates a new {{EventName}} event
    pub fn new(
        {{property1}}: {{property1Type}},
        {{property2}}: {{property2Type}},
    ) -> Self {
        Self {
            {{property1}},
            {{property2}},
            occurred_at: Utc::now(),
        }
    }
}

impl DomainEvent for {{EventName}} {
    fn event_type(&self) -> &str {
        "{{EventName}}"
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }
}
