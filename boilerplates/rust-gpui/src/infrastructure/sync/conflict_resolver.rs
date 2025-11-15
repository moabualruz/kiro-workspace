use chrono::{DateTime, Utc};

/// Conflict resolution strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictStrategy {
    /// Last write wins based on timestamp
    LastWriteWins,
    /// First write wins (local always wins)
    LocalWins,
    /// Remote always wins
    RemoteWins,
}

/// Represents a conflict between local and remote data
#[derive(Debug)]
pub struct Conflict<T> {
    pub local: T,
    pub remote: T,
    pub local_timestamp: DateTime<Utc>,
    pub remote_timestamp: DateTime<Utc>,
}

/// Resolves conflicts between local and remote data
pub struct ConflictResolver {
    strategy: ConflictStrategy,
}

impl ConflictResolver {
    pub fn new(strategy: ConflictStrategy) -> Self {
        Self { strategy }
    }

    /// Resolve a conflict using the configured strategy
    pub fn resolve<T: Clone>(&self, conflict: Conflict<T>) -> T {
        match self.strategy {
            ConflictStrategy::LastWriteWins => {
                if conflict.local_timestamp > conflict.remote_timestamp {
                    conflict.local
                } else {
                    conflict.remote
                }
            }
            ConflictStrategy::LocalWins => conflict.local,
            ConflictStrategy::RemoteWins => conflict.remote,
        }
    }

    /// Get the current strategy
    pub fn strategy(&self) -> ConflictStrategy {
        self.strategy
    }

    /// Change the resolution strategy
    pub fn set_strategy(&mut self, strategy: ConflictStrategy) {
        self.strategy = strategy;
    }
}

impl Default for ConflictResolver {
    fn default() -> Self {
        Self::new(ConflictStrategy::LastWriteWins)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_last_write_wins() {
        let resolver = ConflictResolver::new(ConflictStrategy::LastWriteWins);

        let now = Utc::now();
        let earlier = now - chrono::Duration::hours(1);

        let conflict = Conflict {
            local: "local_data",
            remote: "remote_data",
            local_timestamp: now,
            remote_timestamp: earlier,
        };

        assert_eq!(resolver.resolve(conflict), "local_data");
    }

    #[test]
    fn test_local_wins() {
        let resolver = ConflictResolver::new(ConflictStrategy::LocalWins);

        let now = Utc::now();
        let later = now + chrono::Duration::hours(1);

        let conflict = Conflict {
            local: "local_data",
            remote: "remote_data",
            local_timestamp: now,
            remote_timestamp: later,
        };

        assert_eq!(resolver.resolve(conflict), "local_data");
    }

    #[test]
    fn test_remote_wins() {
        let resolver = ConflictResolver::new(ConflictStrategy::RemoteWins);

        let now = Utc::now();
        let earlier = now - chrono::Duration::hours(1);

        let conflict = Conflict {
            local: "local_data",
            remote: "remote_data",
            local_timestamp: now,
            remote_timestamp: earlier,
        };

        assert_eq!(resolver.resolve(conflict), "remote_data");
    }
}
