//! Summary-based context compaction

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::infrastructure::llm_integration::error::LLMError;
use super::cache::SummaryCache;
use super::compactor::{ContextCompactor, ContentItem, CompactedContext, CompactionConfig};
use super::redaction::RedactionEngine;

/// Trait for summary providers
#[async_trait]
pub trait SummaryProvider: Send + Sync {
    /// Generate summary for text
    async fn summarize(&self, text: &str, max_length: usize) -> Result<String, LLMError>;
}

/// Mock summary provider for testing
pub struct MockSummaryProvider;

#[async_trait]
impl SummaryProvider for MockSummaryProvider {
    async fn summarize(&self, text: &str, max_length: usize) -> Result<String, LLMError> {
        // Simple mock: take first max_length characters
        let summary: String = text.chars().take(max_length).collect();
        Ok(summary)
    }
}

/// Summary-based context compactor
pub struct SummaryContextCompactor {
    config: CompactionConfig,
    summary_cache: SummaryCache,
    redaction_engine: RedactionEngine,
    summary_provider: Box<dyn SummaryProvider>,
}

impl SummaryContextCompactor {
    /// Create a new summary-based context compactor
    pub fn new(
        config: CompactionConfig,
        summary_provider: Box<dyn SummaryProvider>,
    ) -> Self {
        Self {
            config,
            summary_cache: SummaryCache::new(),
            redaction_engine: RedactionEngine::new(),
            summary_provider,
        }
    }

    /// Create with mock summary provider (for testing)
    pub fn with_mock() -> Self {
        Self::new(CompactionConfig::default(), Box::new(MockSummaryProvider))
    }

    /// Calculate content hash
    fn hash_content(content: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    /// Simple token estimation (1 token ≈ 4 characters)
    fn estimate_tokens(&self, text: &str) -> usize {
        (text.len() as f32 / 4.0).ceil() as usize
    }

    /// Determine if content should be summarized
    fn should_summarize(&self, content: &str) -> bool {
        content.len() > self.config.summary_threshold
    }

    /// Summarize content if beneficial
    async fn maybe_summarize(&self, item: &mut ContentItem) -> Result<bool, LLMError> {
        if !self.should_summarize(&item.text) {
            return Ok(false);
        }

        let hash = Self::hash_content(&item.text);

        // Check cache first
        if let Some((cached_summary, summary_tokens)) = self.summary_cache.get(&hash) {
            // Use cached summary if it saves tokens
            if summary_tokens < item.token_count {
                item.text = cached_summary;
                item.token_count = summary_tokens;
                return Ok(true);
            }
            return Ok(false);
        }

        // Generate new summary
        let max_summary_length = (item.text.len() / 3).max(100); // Aim for 1/3 of original
        let summary = self
            .summary_provider
            .summarize(&item.text, max_summary_length)
            .await?;

        let original_tokens = item.token_count;
        let summary_tokens = self.estimate_tokens(&summary);

        // Only use summary if it saves tokens
        if summary_tokens < original_tokens {
            self.summary_cache.set(
                hash,
                summary.clone(),
                original_tokens,
                summary_tokens,
            );
            item.text = summary.clone();
            item.token_count = summary_tokens;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Select and summarize content within token budget
    async fn select_and_summarize(
        &self,
        mut items: Vec<ContentItem>,
        target_tokens: usize,
    ) -> Result<Vec<ContentItem>, LLMError> {
        // First, try to summarize large items
        let mut summarized_items = Vec::new();
        for item in &mut items {
            if self.maybe_summarize(item).await? {
                summarized_items.push(item.id.clone());
            }
        }

        // Sort by priority and token count
        items.sort_by(|a, b| {
            match b.priority.partial_cmp(&a.priority) {
                Some(std::cmp::Ordering::Equal) => a.token_count.cmp(&b.token_count),
                other => other.unwrap_or(std::cmp::Ordering::Equal),
            }
        });

        // Select items within token budget
        let mut selected = Vec::new();
        let mut total_tokens = 0;

        for item in items {
            if total_tokens + item.token_count <= target_tokens
                && selected.len() < self.config.max_items
            {
                total_tokens += item.token_count;
                selected.push(item);
            }
        }

        Ok(selected)
    }
}

#[async_trait]
impl ContextCompactor for SummaryContextCompactor {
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
                    item.token_count = self.estimate_tokens(&item.text);
                }
            }
        }

        // Step 2: Select and summarize content
        let selected_items = self
            .select_and_summarize(items, target_tokens)
            .await?;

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
        (text.len() as f32 / 4.0).ceil() as usize
    }

    fn should_redact(&self, content: &str) -> bool {
        self.redaction_engine.should_redact(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_summary_compactor_with_mock() {
        let compactor = SummaryContextCompactor::with_mock();

        let items = vec![
            ContentItem {
                id: "1".to_string(),
                text: "a".repeat(2000), // Large content
                content_type: "file".to_string(),
                priority: 0.9,
                token_count: 500,
            },
            ContentItem {
                id: "2".to_string(),
                text: "short".to_string(),
                content_type: "file".to_string(),
                priority: 0.5,
                token_count: 2,
            },
        ];

        let result = compactor.compact(items, 300).await.unwrap();
        assert!(result.total_tokens <= 300);
    }

    #[test]
    fn test_should_summarize() {
        let config = CompactionConfig {
            summary_threshold: 100,
            ..Default::default()
        };
        let compactor = SummaryContextCompactor::new(config, Box::new(MockSummaryProvider));

        assert!(compactor.should_summarize(&"a".repeat(200)));
        assert!(!compactor.should_summarize(&"short"));
    }

    #[test]
    fn test_content_hash() {
        let hash1 = SummaryContextCompactor::hash_content("test");
        let hash2 = SummaryContextCompactor::hash_content("test");
        let hash3 = SummaryContextCompactor::hash_content("different");

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_estimate_tokens() {
        let compactor = SummaryContextCompactor::with_mock();
        let tokens = compactor.estimate_tokens("hello world");
        assert!(tokens > 0);
    }
}
