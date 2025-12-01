# Zen Provider Integration - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 1, 2025

**Parent Spec**: `.kiro/specs/ricecoder-providers/`

---

## Overview

Implement Zen provider as a module within ricecoder-providers. Zen is a provider implementation that integrates with the Provider trait and ProviderRegistry from ricecoder-providers. This adds OpenCode's curated AI models to RiceCoder's provider system.

**Implementation Location**: `projects/ricecoder/crates/ricecoder-providers/src/providers/zen.rs`

**Dependency**: ricecoder-providers foundation is already implemented. Zen is a specific provider implementation that uses the Provider trait from ricecoder-providers (similar to OpenAI, Anthropic, Ollama, Google providers already implemented).

**Related Specs**:
- Requirements: `.kiro/specs/ricecoder-zen/requirements.md`
- Design: `.kiro/specs/ricecoder-zen/design.md`
- Providers Spec: `.kiro/specs/ricecoder-providers/requirements.md`
- Providers Tasks: `.kiro/specs/ricecoder-providers/tasks.md`

---

## Implementation Plan

- [x] 1. Create Zen provider module





  - [x] 1.1 Create zen.rs provider module


    - Create `projects/ricecoder/crates/ricecoder-providers/src/providers/zen.rs` file
    - Add module declaration to `projects/ricecoder/crates/ricecoder-providers/src/providers/mod.rs`
    - Re-export ZenProvider from providers module
    - Follow the same pattern as OpenAiProvider, AnthropicProvider, etc.
    - _Requirements: 1.1, 1.2_

  - [x] 1.2 Define Zen API data models

    - Implement `ZenListModelsResponse` struct for API responses
    - Implement `ZenChatRequest` and `ZenChatResponse` for chat operations
    - Implement `ZenModel` struct with pricing information
    - Use serde for JSON serialization/deserialization
    - _Requirements: 1.1, 2.1, 3.1_

- [ ] 2. Implement ZenProvider struct and Provider trait


  - [x] 2.1 Create ZenProvider struct

    - Implement `ZenProvider` struct with http_client, api_key, base_url fields
    - Implement `new()` constructor that validates API key
    - Implement `with_base_url()` for custom endpoints
    - _Requirements: 1.1, 1.2_

  - [x] 2.2 Implement Provider trait methods

    - Implement `id()` returning "zen"
    - Implement `name()` returning "OpenCode Zen"
    - Implement `models()` returning list of available models
    - Implement `chat()` for non-streaming chat requests
    - Implement `chat_stream()` for streaming chat requests
    - Implement `count_tokens()` for token counting
    - Implement `health_check()` for API availability verification
    - _Requirements: 1.1, 1.2, 2.1, 3.1, 4.1, 5.1_

- [ ] 3. Implement Zen API client methods


  - [x] 3.1 Implement model listing endpoint

    - Create `list_models()` method to fetch available models from Zen API
    - Parse response into `Vec<ModelInfo>`
    - Handle API errors and network failures
    - _Requirements: 2.1, 2.2_

  - [x] 3.2 Implement chat completion endpoint

    - Create `chat()` method for non-streaming requests
    - Create `chat_stream()` method for streaming requests
    - Implement request marshaling (convert to Zen API format)
    - Implement response unmarshaling (parse Zen API response)
    - Handle streaming response parsing
    - _Requirements: 3.1, 3.2_

  - [x] 3.3 Implement token counting endpoint

    - Create `count_tokens()` method to count tokens for content
    - Use Zen's token counting API
    - Handle API errors gracefully
    - _Requirements: 4.1, 4.2_

  - [x] 3.4 Implement error handling and retry logic

    - Implement exponential backoff for transient errors (max 3 retries)
    - Handle rate limiting (429 responses)
    - Handle authentication errors (401 responses)
    - Log all errors with context (never log API keys)
    - Implement timeout handling (30 seconds)
    - _Requirements: 3.1, 3.2_

- [ ] 4. Implement model discovery and caching


  - [x] 4.1 Implement model caching in ZenProvider

    - Cache models with TTL (5 minutes)
    - Implement cache invalidation on expiration
    - Implement cache refresh logic
    - Log cache hits and misses for observability
    - _Requirements: 2.1, 2.2_

- [ ] 5. Implement health checks


  - [x] 5.1 Implement health check method

    - Implement `health_check()` method in ZenProvider
    - Verify Zen API availability
    - Check API key validity
    - Implement caching with TTL (1 minute)
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ] 6. Write unit tests for ZenProvider


  - [x] 6.1 Write unit tests for ZenProvider


    - Test all Provider trait methods
    - Test error handling for each method
    - Test configuration loading
    - Test model listing with mock responses
    - Test chat completion with mock responses
    - Test token counting with mock responses
    - Test error handling (auth, rate limit, network)
    - Test retry logic with transient failures
    - Test timeout handling
    - Test cache hit/miss behavior
    - Test cache expiration and refresh
    - Test health check logic
    - _Requirements: 1.1, 1.2, 2.1, 3.1, 4.1, 5.1_

- [ ] 7. Write property-based tests


  - [x] 7.1 Write property test for provider trait implementation


    - **Feature: ricecoder-zen, Property 1: Provider Trait Implementation**
    - **Validates: Requirements 1.1, 1.2**
    - For any ZenProvider method call with same input, behavior SHALL be consistent
    - Generate random method calls and verify consistent behavior

  - [x] 7.2 Write property test for model caching

    - **Feature: ricecoder-zen, Property 2: Model Caching Correctness**
    - **Validates: Requirements 2.2, 2.4**
    - For any valid cache, cached models SHALL be returned without API call
    - Generate model requests and verify cache behavior

  - [x] 7.3 Write property test for token counting accuracy

    - **Feature: ricecoder-zen, Property 3: Token Counting Accuracy**
    - **Validates: Requirements 4.1, 4.2**
    - For any content, token count SHALL be within 5% of actual tokens
    - Generate random content and verify token count accuracy

  - [x] 7.4 Write property test for authentication persistence

    - **Feature: ricecoder-zen, Property 4: Authentication Persistence**
    - **Validates: Requirements 1.3, 1.4**
    - For any valid API key, requests SHALL succeed without re-authentication
    - Generate multiple sequential requests and verify all succeed

  - [x] 7.5 Write property test for health check reliability

    - **Feature: ricecoder-zen, Property 5: Health Check Reliability**
    - **Validates: Requirements 5.1, 5.2, 5.3, 5.4, 5.5**
    - For any health check, result SHALL accurately reflect API availability
    - Simulate various API states and verify health check accuracy

- [ ] 8. Checkpoint - Ensure all tests pass




  - Run all unit tests: `cargo test --lib -p ricecoder-providers`
  - Run clippy: `cargo clippy -p ricecoder-providers -- -D warnings`
  - Verify no compiler warnings
  - Ask the user if questions arise

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-zen/requirements.md`
- **Design**: `.kiro/specs/ricecoder-zen/design.md`
- **Providers Spec**: `.kiro/specs/ricecoder-providers/requirements.md`
- **Providers Tasks**: `.kiro/specs/ricecoder-providers/tasks.md`
- **Providers Design**: `.kiro/specs/ricecoder-providers/design.md`

