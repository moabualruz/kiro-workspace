//! Property-based tests for context compaction
//!
//! **Feature: ricecoder-providers, Property 4: Context Compaction Preservation**
//! **Validates: Requirements 7.1, 7.2**
//!
//! Tests that compaction preserves semantic meaning while reducing token count below target.

use proptest::prelude::*;
use workspace_tools::infrastructure::llm_integration::context_compaction::{
    CompactionConfig, ContentItem, ContextCompactor, DefaultContextCompactor,
    EmbeddingContextCompactor, MockEmbeddingProvider, MockSummaryProvider, SummaryContextCompactor,
};

/// Strategy for generating valid content items
fn content_item_strategy() -> impl Strategy<Value = ContentItem> {
    (
        "[a-z0-9]{1,20}",
        "[a-zA-Z0-9 .,!?]{10,500}",
        prop_oneof!["file", "message", "context"],
        0.1f32..=1.0f32,
        10usize..=200usize,
    )
        .prop_map(
            |(id, text, content_type, priority, token_count)| ContentItem {
                id,
                text,
                content_type: content_type.to_string(),
                priority,
                token_count,
            },
        )
}

/// Strategy for generating valid content item vectors
fn content_items_strategy() -> impl Strategy<Value = Vec<ContentItem>> {
    prop::collection::vec(content_item_strategy(), 1..10)
}

/// Property 4.1: Compaction respects token budget
///
/// For any context and token budget, the compacted context should have
/// total tokens less than or equal to the target budget.
#[tokio::test]
async fn prop_compaction_respects_token_budget() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    proptest!(|(items in content_items_strategy(), target_tokens in 100usize..=5000usize)| {
        let result = futures::executor::block_on(compactor.compact(items.clone(), target_tokens));

        prop_assert!(result.is_ok(), "Compaction should succeed");
        let compacted = result.unwrap();
        prop_assert!(
            compacted.total_tokens <= target_tokens,
            "Compacted tokens {} should be <= target {}",
            compacted.total_tokens,
            target_tokens
        );
    });
}

/// Property 4.2: Compaction reduces token count
///
/// For any context with multiple items, compaction should reduce or maintain
/// the total token count (never increase it).
#[tokio::test]
async fn prop_compaction_reduces_tokens() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    proptest!(|(items in content_items_strategy())| {
        let original_tokens: usize = items.iter().map(|i| i.token_count).sum();
        let target_tokens = (original_tokens as f32 * 0.8) as usize;

        let result = futures::executor::block_on(compactor.compact(items, target_tokens));

        prop_assert!(result.is_ok());
        let compacted = result.unwrap();
        prop_assert!(
            compacted.total_tokens <= original_tokens,
            "Compacted tokens {} should be <= original {}",
            compacted.total_tokens,
            original_tokens
        );
    });
}

/// Property 4.3: High-priority items are preserved
///
/// For any context, items with higher priority should be more likely to be
/// included in the compacted context than low-priority items.
#[tokio::test]
async fn prop_high_priority_items_preserved() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    proptest!(|(mut items in content_items_strategy())| {
        // Ensure a high-priority item exists, plus a low-priority item when possible
        if let Some(item) = items.first_mut() {
            item.priority = 0.9;
            item.token_count = 50;
        }
        if items.len() >= 2 {
            items[1].priority = 0.1;
            items[1].token_count = 50;
        }

        let target_tokens = 100;
        let result = futures::executor::block_on(compactor.compact(items.clone(), target_tokens));

        prop_assert!(result.is_ok());
        let compacted = result.unwrap();

        // Check if the high-priority item is included when one was supplied
        if !items.is_empty() {
            let high_priority_included = compacted.items.iter().any(|i| i.priority >= 0.8);
            prop_assert!(
                high_priority_included,
                "High-priority items should be included when possible"
            );
        }
    });
}

/// Property 4.4: Compaction preserves item integrity
///
/// For any compacted context, all included items should be valid and
/// have consistent data (id, text, token_count).
#[tokio::test]
async fn prop_compaction_preserves_item_integrity() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    proptest!(|(items in content_items_strategy())| {
        let target_tokens = 1000;
        let result = futures::executor::block_on(compactor.compact(items, target_tokens));

        prop_assert!(result.is_ok());
        let compacted = result.unwrap();

        // Check that all items have valid data
        for item in &compacted.items {
            prop_assert!(!item.id.is_empty(), "Item ID should not be empty");
            prop_assert!(!item.text.is_empty(), "Item text should not be empty");
            prop_assert!(item.token_count > 0, "Item token count should be positive");
            prop_assert!(item.priority >= 0.0 && item.priority <= 1.0, "Priority should be 0-1");
        }
    });
}

/// Property 4.5: Reduction percentage is accurate
///
/// For any compacted context, the reduction percentage should accurately
/// reflect the token reduction.
#[tokio::test]
async fn prop_reduction_percentage_accurate() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    proptest!(|(items in content_items_strategy())| {
        let original_tokens: usize = items.iter().map(|i| i.token_count).sum();
        let target_tokens = (original_tokens as f32 * 0.7) as usize;

        let result = futures::executor::block_on(compactor.compact(items, target_tokens));

        prop_assert!(result.is_ok());
        let compacted = result.unwrap();

        // Calculate expected reduction
        let expected_reduction = if original_tokens > 0 {
            ((original_tokens - compacted.total_tokens) as f32 / original_tokens as f32) * 100.0
        } else {
            0.0
        };

        // Allow small floating point error
        let error_margin = 0.1;
        prop_assert!(
            (compacted.reduction_percentage - expected_reduction).abs() < error_margin,
            "Reduction percentage {} should match expected {}",
            compacted.reduction_percentage,
            expected_reduction
        );
    });
}

/// Property 4.6: Embedding-based compaction respects token budget
///
/// For any context and token budget, embedding-based compaction should
/// also respect the token budget.
#[tokio::test]
async fn prop_embedding_compaction_respects_budget() {
    let config = CompactionConfig::default();
    let compactor = EmbeddingContextCompactor::with_mock();

    proptest!(|(items in content_items_strategy(), target_tokens in 100usize..=5000usize)| {
        let result = futures::executor::block_on(compactor.compact(items, target_tokens));

        prop_assert!(result.is_ok());
        let compacted = result.unwrap();
        prop_assert!(
            compacted.total_tokens <= target_tokens,
            "Embedding compaction should respect token budget"
        );
    });
}

/// Property 4.7: Summary-based compaction respects token budget
///
/// For any context and token budget, summary-based compaction should
/// also respect the token budget.
#[tokio::test]
async fn prop_summary_compaction_respects_budget() {
    let config = CompactionConfig::default();
    let compactor = SummaryContextCompactor::with_mock();

    proptest!(|(items in content_items_strategy(), target_tokens in 100usize..=5000usize)| {
        let result = futures::executor::block_on(compactor.compact(items, target_tokens));

        prop_assert!(result.is_ok());
        let compacted = result.unwrap();
        prop_assert!(
            compacted.total_tokens <= target_tokens,
            "Summary compaction should respect token budget"
        );
    });
}

/// Property 4.8: Compaction is deterministic
///
/// For any context, compacting it twice with the same configuration
/// should produce the same result.
#[tokio::test]
async fn prop_compaction_is_deterministic() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    proptest!(|(items in content_items_strategy(), target_tokens in 100usize..=5000usize)| {
        let result1 = futures::executor::block_on(compactor.compact(items.clone(), target_tokens));
        let result2 = futures::executor::block_on(compactor.compact(items, target_tokens));

        prop_assert!(result1.is_ok() && result2.is_ok());
        let compacted1 = result1.unwrap();
        let compacted2 = result2.unwrap();

        prop_assert_eq!(
            compacted1.total_tokens, compacted2.total_tokens,
            "Compaction should be deterministic"
        );
        prop_assert_eq!(
            compacted1.items.len(), compacted2.items.len(),
            "Same number of items should be selected"
        );
    });
}

/// Property 4.9: Empty input handling
///
/// For empty input, compaction should return empty result without error.
#[tokio::test]
async fn prop_empty_input_handling() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    let result = compactor.compact(vec![], 1000).await;

    assert!(result.is_ok(), "Empty input should not cause error");
    let compacted = result.unwrap();
    assert_eq!(
        compacted.items.len(),
        0,
        "Empty input should produce empty output"
    );
    assert_eq!(
        compacted.total_tokens, 0,
        "Empty output should have zero tokens"
    );
}

/// Property 4.10: Zero token budget handling
///
/// For zero token budget, compaction should return empty result.
#[tokio::test]
async fn prop_zero_token_budget_handling() {
    let config = CompactionConfig::default();
    let compactor = DefaultContextCompactor::new(config);

    proptest!(|(items in content_items_strategy())| {
        let result = futures::executor::block_on(compactor.compact(items, 0));

        prop_assert!(result.is_ok());
        let compacted = result.unwrap();
        prop_assert_eq!(compacted.items.len(), 0, "Zero budget should produce empty result");
        prop_assert_eq!(compacted.total_tokens, 0, "Zero budget should have zero tokens");
    });
}
