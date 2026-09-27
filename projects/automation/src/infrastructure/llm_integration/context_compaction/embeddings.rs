//! Embedding-based content selection for context compaction

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::cache::EmbeddingsCache;
use super::compactor::{CompactedContext, CompactionConfig, ContentItem, ContextCompactor};
use super::redaction::RedactionEngine;
use crate::infrastructure::llm_integration::error::LLMError;

/// Embedding vector representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Embedding {
    /// Vector values
    pub vector: Vec<f32>,
}

impl Embedding {
    /// Calculate cosine similarity between two embeddings
    pub fn cosine_similarity(&self, other: &Embedding) -> f32 {
        if self.vector.is_empty() || other.vector.is_empty() {
            return 0.0;
        }

        let dot_product: f32 = self
            .vector
            .iter()
            .zip(&other.vector)
            .map(|(a, b)| a * b)
            .sum();

        let magnitude_a: f32 = self.vector.iter().map(|x| x * x).sum::<f32>().sqrt();
        let magnitude_b: f32 = other.vector.iter().map(|x| x * x).sum::<f32>().sqrt();

        if magnitude_a == 0.0 || magnitude_b == 0.0 {
            return 0.0;
        }

        dot_product / (magnitude_a * magnitude_b)
    }
}

/// Trait for embedding providers
#[async_trait]
pub trait EmbeddingProvider: Send + Sync {
    /// Generate embedding for text
    async fn embed(&self, text: &str) -> Result<Embedding, LLMError>;

    /// Generate embeddings for multiple texts
    async fn embed_batch(&self, texts: Vec<&str>) -> Result<Vec<Embedding>, LLMError> {
        let mut embeddings = Vec::new();
        for text in texts {
            embeddings.push(self.embed(text).await?);
        }
        Ok(embeddings)
    }
}

/// Mock embedding provider for testing
pub struct MockEmbeddingProvider;

#[async_trait]
impl EmbeddingProvider for MockEmbeddingProvider {
    async fn embed(&self, text: &str) -> Result<Embedding, LLMError> {
        // Simple mock: create a deterministic embedding based on text hash
        let hash = text.len() as f32 / 100.0;
        Ok(Embedding {
            vector: vec![hash, hash * 0.5, hash * 0.25, hash * 0.125],
        })
    }
}

/// Embedding-based context compactor
pub struct EmbeddingContextCompactor {
    config: CompactionConfig,
    embeddings_cache: EmbeddingsCache,
    redaction_engine: RedactionEngine,
    embedding_provider: Box<dyn EmbeddingProvider>,
}

impl EmbeddingContextCompactor {
    /// Create a new embedding-based context compactor
    pub fn new(config: CompactionConfig, embedding_provider: Box<dyn EmbeddingProvider>) -> Self {
        Self {
            config,
            embeddings_cache: EmbeddingsCache::new(),
            redaction_engine: RedactionEngine::new(),
            embedding_provider,
        }
    }

    /// Create with mock embedding provider (for testing)
    pub fn with_mock() -> Self {
        Self::new(CompactionConfig::default(), Box::new(MockEmbeddingProvider))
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

    /// Calculate relevance score based on embedding similarity
    async fn calculate_relevance_scores(
        &self,
        items: &[ContentItem],
        query_embedding: &Embedding,
    ) -> Result<HashMap<String, f32>, LLMError> {
        let mut scores = HashMap::new();

        for item in items {
            let hash = Self::hash_content(&item.text);

            // Try to get from cache
            let embedding = if let Some(cached) = self.embeddings_cache.get(&hash) {
                Embedding { vector: cached }
            } else {
                // Generate new embedding
                let embedding = self.embedding_provider.embed(&item.text).await?;
                self.embeddings_cache
                    .set(hash.clone(), embedding.vector.clone());
                embedding
            };

            // Calculate similarity
            let similarity = query_embedding.cosine_similarity(&embedding);
            scores.insert(item.id.clone(), similarity);
        }

        Ok(scores)
    }

    /// Select most relevant content within token budget
    async fn select_relevant_content(
        &self,
        items: Vec<ContentItem>,
        target_tokens: usize,
        query: &str,
    ) -> Result<Vec<ContentItem>, LLMError> {
        // Generate query embedding
        let query_embedding = self.embedding_provider.embed(query).await?;

        // Calculate relevance scores
        let relevance_scores = self
            .calculate_relevance_scores(&items, &query_embedding)
            .await?;

        // Sort items by combined score (relevance + priority)
        let mut scored_items: Vec<_> = items
            .into_iter()
            .map(|item| {
                let relevance = relevance_scores.get(&item.id).copied().unwrap_or(0.0);
                let combined_score = (relevance * 0.7) + (item.priority * 0.3);
                (item, combined_score)
            })
            .collect();

        scored_items.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Select items within token budget
        let mut selected = Vec::new();
        let mut total_tokens = 0;

        for (item, _) in scored_items {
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
impl ContextCompactor for EmbeddingContextCompactor {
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

        // Step 2: Use embeddings to select most relevant content
        let query = "relevant code and context"; // Default query
        let selected_items = self
            .select_relevant_content(items, target_tokens, query)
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

    #[test]
    fn test_embedding_cosine_similarity() {
        let emb1 = Embedding {
            vector: vec![1.0, 0.0, 0.0],
        };
        let emb2 = Embedding {
            vector: vec![1.0, 0.0, 0.0],
        };
        let emb3 = Embedding {
            vector: vec![0.0, 1.0, 0.0],
        };

        assert!((emb1.cosine_similarity(&emb2) - 1.0).abs() < 0.001);
        assert!((emb1.cosine_similarity(&emb3)).abs() < 0.001);
    }

    #[tokio::test]
    async fn test_embedding_compactor_with_mock() {
        let compactor = EmbeddingContextCompactor::with_mock();

        let items = vec![
            ContentItem {
                id: "1".to_string(),
                text: "important content".to_string(),
                content_type: "file".to_string(),
                priority: 0.9,
                token_count: 10,
            },
            ContentItem {
                id: "2".to_string(),
                text: "less important".to_string(),
                content_type: "file".to_string(),
                priority: 0.3,
                token_count: 10,
            },
        ];

        let result = compactor.compact(items, 20).await.unwrap();
        assert!(result.total_tokens <= 20);
    }

    #[test]
    fn test_content_hash() {
        let hash1 = EmbeddingContextCompactor::hash_content("test");
        let hash2 = EmbeddingContextCompactor::hash_content("test");
        let hash3 = EmbeddingContextCompactor::hash_content("different");

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }
}
