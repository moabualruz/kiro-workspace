//! Context compaction for token-efficient context management
//!
//! This module provides functionality to compact context for remote models,
//! reducing token usage while preserving semantic meaning.
//!
//! # Features
//!
//! - Token budget management
//! - Content prioritization
//! - Embedding-based relevance scoring
//! - Summary-based compaction
//! - Privacy redaction for sensitive content
//!
//! # Example
//!
//! ```ignore
//! let compactor = ContextCompactor::new(config);
//! let compacted = compactor.compact(&context, 4000).await?;
//! ```

pub mod cache;
pub mod compactor;
pub mod embeddings;
pub mod redaction;
pub mod summarization;

pub use cache::{EmbeddingsCache, SummaryCache};
pub use compactor::{ContextCompactor, CompactedContext, CompactionConfig, ContentItem};
pub use embeddings::{Embedding, EmbeddingProvider, EmbeddingContextCompactor, MockEmbeddingProvider};
pub use redaction::{RedactionRule, RedactionEngine};
pub use summarization::{SummaryProvider, SummaryContextCompactor, MockSummaryProvider};
