//! Core context compaction interface and implementation

use std::collections::HashMap;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::infrastructure::llm_integration::error::LLMError;
use super::cache::{EmbeddingsCache, SummaryCache};
use super::redaction::RedactionEngine;

/// Configuration for context compaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactionConfig {
    /// Enable embedding-based prioritization
    pub use_embeddings: bool,
    /// Enable summary-based compaction
    pub use_summaries: bool,
    /// Enable privacy redaction
    pub enable_redaction: bool,
    /// Minimum content length to consider for summarization (in characters)
    pub summary_threshold: usize,
    /// Maximum number of content items to include
    pub max_items: usize,
}

impl Default for CompactionConfig {
    fn default() -> Self {
        Self {
            use_embeddings: true,
            use_summaries: true,
            enable_redaction: true,
            summary_threshold: 1000,
            max_items: 50,
        }
    }
}

/// Represents a piece of content to be compacted
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentItem {
    /// Unique identifier for the content
    pub id: String,
    /// Content text
    pub text: String,
    /// Content type (e.g., "file", "message", "context")
    pub content_type: String,
    /// Priority score (0.0 to 1.0, higher = more important)
    pub priority: f32,
    /// Estimated token count
    pub token_count: usize,
}

/// Result of context compaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactedContext {
    /// Selected content items
    pub items: Vec<ContentItem>,
    /// Total token count of compacted context
    pub total_tokens: usize,
    /// Reduction percentage (0.0 to 100.0)
    pub reduction_percentage: f32,
    /// Items that were redacted
    pub redacted_items: Vec<String>,
    /// Items that were summarized
    pub summarized_items: Vec<String>,
}

/// Trait for context compaction strategies
#[async_trait]
pub trait ContextCompactor: Send + Sync {
    /// Compact context to fit within token budget
    ///
    /// # Arguments
    ///
    /// * `items` - Content items to compact
    /// * `target_tokens` - Target token budget
    ///
    /// # Returns
    ///
    /// Compacted context with selected items
    async fn compact(
        &self,
        items: Vec<ContentItem>,
        target_tokens: usize,
    ) -> Result<CompactedContext, LLMError>;

    /// Estimate token count for content
    fn estimate_tokens(&self, text: &str) -> usize;

    /// Check if content should be redacted
    fn should_redact(&self, content: &str) -> bool;
}

/// Default context compactor implementation
pub struct DefaultContextCompactor {
    config: CompactionConfig,
    embeddings_cache: EmbeddingsCache,
    summary_cache: SummaryCache,
    redaction_engine: RedactionEngine,
}

impl DefaultContextCompactor {
    /// Create a new context compactor
    pub fn new(config: CompactionConfig) -> Self {
        Self {
            config,
            embeddings_cache: EmbeddingsCache::new(),
            summary_cache: SummaryCache::new(),
            redaction_engine: RedactionEngine::new(),
        }
    }

    /// Simple token estimation (1 token ≈ 4 characters)
    fn estimate_tokens_internal(&self, text: &str) -> usize {
        (text.len() as f32 / 4.0).ceil() as usize
    }

    /// Prioritize content items based on token budget
    fn prioritize_items(
        &self,
        items: Vec<ContentItem>,
        target_tokens: usize,
    ) -> Vec<ContentItem> {
        let mut sorted_items = items;
        
        // Sort by priority (descending) and then by token count (ascending)
        sorted_items.sort_by(|a, b| {
            match b.priority.partial_cmp(&a.priority) {
                Some(std::cmp::Ordering::Equal) => a.token_count.cmp(&b.token_count),
                other => other.unwrap_or(std::cmp::Ordering::Equal),
            }
        });

        // Select items that fit within token budget
        let mut selected = Vec::new();
        let mut total_tokens = 0;

        for item in sorted_items {
            if total_tokens + item.token_count <= target_tokens
                && selected.len() < self.config.max_items
            {
                total_tokens += item.token_count;
                selected.push(item);
            }
        }

        selected
    }
}

#[async_trait]
impl ContextCompactor for DefaultContextCompactor {
    async fn compact(
        &self,
        mut items: Vec<ContentItem>,
        target_tokens: usize,
    ) -> Result<CompactedContext, LLMError> {
        let original_tokens: usize = items.iter().map(|i| i.token_count).sum();
        let mut redacted_items = Vec::new();

        // Step 1: Apply redaction if enabled
        if self.config.enable_redaction {
            for item in &mut items {
                if self.redaction_engine.should_redact(&item.text) {
                    redacted_items.push(item.id.clone());
                    item.text = self.redaction_engine.redact(&item.text);
                    item.token_count = self.estimate_tokens_internal(&item.text);
                }
            }
        }

        // Step 2: Prioritize content based on token budget
        let selected_items = self.prioritize_items(items, target_tokens);

        let total_tokens: usize = selected_items.iter().map(|i| i.token_count).sum();
        let reduction_percentage = if original_tokens > 0 {
            ((original_tokens - total_tokens) as f32 / original_tokens as f32) * 100.0
        } else {
            0.0
        };

        Ok(CompactedContext {
            items: selected_items,
            total_tokens,
            reduction_percentage,
            redacted_items,
            summarized_items: Vec::new(),
        })
    }

    fn estimate_tokens(&self, text: &str) -> usize {
        self.estimate_tokens_internal(text)
    }

    fn should_redact(&self, content: &str) -> bool {
        self.redaction_engine.should_redact(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_compact_respects_token_budget() {
        let config = CompactionConfig::default();
        let compactor = DefaultContextCompactor::new(config);

        let items = vec![
            ContentItem {
                id: "1".to_string(),
                text: "a".repeat(100),
                content_type: "file".to_string(),
                priority: 0.9,
                token_count: 25,
            },
            ContentItem {
                id: "2".to_string(),
                text: "b".repeat(100),
                content_type: "file".to_string(),
                priority: 0.5,
                token_count: 25,
            },
            ContentItem {
                id: "3".to_string(),
                text: "c".repeat(100),
                content_type: "file".to_string(),
                priority: 0.3,
                token_count: 25,
            },
        ];

        let result = compactor.compact(items, 50).await.unwrap();
        assert!(result.total_tokens <= 50);
        assert!(result.items.len() <= 2);
    }

    #[tokio::test]
    async fn test_compact_prioritizes_high_priority_items() {
        let config = CompactionConfig::default();
        let compactor = DefaultContextCompactor::new(config);

        let items = vec![
            ContentItem {
                id: "low".to_string(),
                text: "low priority".to_string(),
                content_type: "file".to_string(),
                priority: 0.1,
                token_count: 10,
            },
            ContentItem {
                id: "high".to_string(),
                text: "high priority".to_string(),
                content_type: "file".to_string(),
                priority: 0.9,
                token_count: 10,
            },
        ];

        let result = compactor.compact(items, 15).await.unwrap();
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].id, "high");
    }

    #[test]
    fn test_estimate_tokens() {
        let config = CompactionConfig::default();
        let compactor = DefaultContextCompactor::new(config);

        // 4 characters ≈ 1 token
        let tokens = compactor.estimate_tokens("hello world");
        assert!(tokens > 0);
    }
}
