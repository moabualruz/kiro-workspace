# Local Models Provider - Implementation Plan

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

**Parent Spec**: `.kiro/specs/ricecoder-providers/`

---

## Overview

Implement Ollama provider as a module within ricecoder-providers. Ollama is a provider implementation that integrates with the Provider trait and ProviderRegistry from ricecoder-providers. This adds local model support to RiceCoder's provider system.

**Implementation Location**: `ricecoder-providers/src/providers/ollama.rs`

**Dependency**: Requires ricecoder-providers to be implemented first. Ollama is a specific provider implementation that uses the Provider trait from ricecoder-providers.

---

## Implementation Plan

- [ ] 1. Create Ollama provider module in ricecoder-providers

  - [ ] 1.1 Create ollama.rs provider module
    - Create `ricecoder-providers/src/providers/ollama.rs` file
    - Add module declaration to `ricecoder-providers/src/providers/mod.rs`
    - Re-export OllamaProvider from providers module
    - _Requirements: 1.1, 1.2_

  - [ ] 1.2 Define Ollama data models
    - Implement `OllamaModel` struct extending ModelInfo from ricecoder-providers
    - Implement `OllamaChatRequest` and `OllamaChatResponse` for chat operations
    - Implement `TokenUsage` struct for token tracking
    - _Requirements: 1.1, 2.1, 3.1_

  - [ ] 1.3 Define Ollama error types
    - Create `OllamaError` enum with variants: ConnectionFailed, ModelNotFound, ApiError, NetworkError, Timeout
    - Implement error display and conversion traits
    - Implement conversion from reqwest errors
    - Implement conversion to ProviderError for consistency
    - _Requirements: 1.1_

- [ ] 2. Implement OllamaProvider struct and Provider trait

  - [ ] 2.1 Create OllamaProvider struct
    - Implement `OllamaProvider` struct with http_client, base_url, config fields
    - Implement `new()` constructor that takes config
    - Implement `from_config()` to load from ricecoder-storage configuration
    - _Requirements: 1.1, 1.2_

  - [ ] 2.2 Implement Provider trait methods
    - Implement `id()` returning "ollama"
    - Implement `name()` returning "Ollama (Local Models)"
    - Implement `models()` returning list of available models (cached)
    - Implement `chat()` for non-streaming chat requests
    - Implement `chat_stream()` for streaming chat requests
    - Implement `count_tokens()` for token counting
    - Implement `health_check()` for Ollama availability verification
    - _Requirements: 1.1, 1.2, 2.1, 3.1_

  - [ ] 2.3 Write unit tests for OllamaProvider
    - Test all Provider trait methods
    - Test error handling for each method
    - Test configuration loading
    - _Requirements: 1.1, 1.2_

- [ ] 3. Implement Ollama API client

  - [ ] 3.1 Create HTTP client for Ollama API
    - Implement `OllamaApiClient` struct wrapping reqwest client
    - Configure client with base URL and timeout
    - Implement request builder with proper error handling
    - Implement response parsing with error mapping
    - _Requirements: 2.1, 3.1_

  - [ ] 3.2 Implement model listing endpoint
    - Create `list_models()` method to fetch available models from Ollama
    - Parse response into `Vec<OllamaModel>`
    - Implement caching with TTL (5 minutes)
    - Handle API errors and connection failures
    - _Requirements: 2.1, 2.2_

  - [ ] 3.3 Implement chat completion endpoint
    - Create `chat()` method for non-streaming requests
    - Create `chat_stream()` method for streaming requests
    - Implement request marshaling (convert to Ollama API format)
    - Implement response unmarshaling (parse Ollama API response)
    - Handle streaming response parsing
    - _Requirements: 3.1, 3.2_

  - [ ] 3.4 Implement error handling and retry logic
    - Implement exponential backoff for transient errors (max 3 retries)
    - Handle connection failures
    - Handle model not found errors
    - Log all errors with context
    - Implement timeout handling
    - _Requirements: 3.1, 3.2_

  - [ ] 3.5 Write unit tests for API client
    - Test model listing with mock responses
    - Test chat completion with mock responses
    - Test error handling (connection, model not found, network)
    - Test retry logic with transient failures
    - Test timeout handling
    - _Requirements: 2.1, 3.1_

- [ ] 4. Implement model discovery and caching

  - [ ] 4.1 Create model caching system
    - Implement `ModelCache` struct with TTL (5 minutes)
    - Implement cache invalidation on expiration
    - Implement cache refresh logic
    - Log cache hits and misses for observability
    - _Requirements: 2.1, 2.2_

  - [ ] 4.2 Integrate caching with OllamaProvider
    - Update `models()` method to use cache
    - Implement automatic refresh on cache expiration
    - Handle cache miss by fetching from Ollama
    - Return cached models when available
    - _Requirements: 2.1, 2.2_

  - [ ] 4.3 Write unit tests for model caching
    - Test cache hit behavior
    - Test cache miss behavior
    - Test cache expiration and refresh
    - Test error handling when Ollama unavailable
    - Test concurrent access to cache
    - _Requirements: 2.1, 2.2_

- [ ] 5. Implement health checks

  - [ ] 5.1 Create health check system
    - Implement `health_check()` method in OllamaProvider
    - Verify Ollama is running and accessible
    - Implement caching with TTL (1 minute)
    - _Requirements: 1.1, 1.2_

  - [ ] 5.2 Implement health check logic
    - Call Ollama health endpoint
    - Return success if Ollama is available
    - Return connectivity error if Ollama is unreachable
    - Cache health check results
    - _Requirements: 1.1, 1.2_

  - [ ] 5.3 Write unit tests for health checks
    - Test successful health check
    - Test health check with unreachable Ollama
    - Test health check caching
    - Test cache expiration and refresh
    - _Requirements: 1.1, 1.2_

- [ ] 6. Integrate Ollama with ricecoder-providers system

  - [ ] 6.1 Register Ollama provider with ProviderRegistry
    - Create factory function to instantiate OllamaProvider
    - Register with ricecoder-providers ProviderRegistry
    - Ensure Ollama is available as option in provider selection
    - Implement provider discovery by ID ("ollama")
    - _Requirements: 1.1, 1.2_

  - [ ] 6.2 Integrate with ricecoder-storage for configuration
    - Load Ollama configuration from ricecoder-storage
    - Support configuration updates
    - Implement configuration validation
    - _Requirements: 1.1, 1.2_

  - [ ] 6.3 Write integration tests for provider integration
    - Test Ollama provider registration with registry
    - Test model listing through provider interface
    - Test chat completion through provider interface
    - Test health check through provider interface
    - Test configuration loading and persistence
    - _Requirements: 1.1, 1.2, 2.1, 3.1_

- [ ]* 7. Write property-based tests

  - [ ]* 7.1 Write property test for provider trait implementation
    - **Feature: ricecoder-local-models, Property 1: Provider Trait Implementation**
    - **Validates: Requirements 1.1, 1.2**
    - For any OllamaProvider method call with same input, behavior SHALL be consistent
    - Generate random method calls and verify consistent behavior

  - [ ]* 7.2 Write property test for model caching
    - **Feature: ricecoder-local-models, Property 2: Model Caching Correctness**
    - **Validates: Requirements 2.1, 2.2**
    - For any valid cache, cached models SHALL be returned without API call
    - Generate model requests and verify cache behavior

  - [ ]* 7.3 Write property test for health check reliability
    - **Feature: ricecoder-local-models, Property 3: Health Check Reliability**
    - **Validates: Requirements 1.1, 1.2**
    - For any health check, result SHALL accurately reflect Ollama availability
    - Simulate various Ollama states and verify health check accuracy

- [ ] 8. Checkpoint - Ensure all tests pass
  - Run all unit tests: `cargo test --lib`
  - Run all integration tests: `cargo test --test '*'`
  - Run clippy: `cargo clippy -- -D warnings`
  - Verify no compiler warnings
  - Ask the user if questions arise
    - Pull models from registry
    - Progress reporting
    - Handle interruptions
    - _Requirements: 2.3_

  - [ ] 2.3 Implement model selection
    - Select model by name
    - Validate model availability
    - Default model fallback
    - _Requirements: 2.4, 2.5_

  - [ ]* 2.4 Write property test for model listing
    - **Property 2: Model Listing Consistency**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 3. Health Monitoring
  - Monitor Ollama availability
  - _Requirements: 3.1-3.4_

  - [ ] 3.1 Implement health check
    - Check Ollama running
    - Check model loaded
    - Report status
    - _Requirements: 3.1_

  - [ ] 3.2 Implement graceful degradation
    - Handle Ollama unavailable
    - Suggest fallback options
    - Clear error messages
    - _Requirements: 3.2_

  - [ ] 3.3 Implement auto-start (optional)
    - Detect Ollama not running
    - Offer to start Ollama
    - _Requirements: 3.3_

  - [ ]* 3.4 Write property test for graceful degradation
    - **Property 3: Graceful Degradation**
    - **Validates: Requirements 3.1, 3.2**

- [ ] 4. Configuration
  - Local model configuration
  - _Requirements: 4.1-4.4_

  - [ ] 4.1 Implement configuration loading
    - Load from global config
    - Load from project config
    - Environment variable overrides
    - _Requirements: 4.1, 4.2_

  - [ ] 4.2 Implement model settings
    - Per-model configuration
    - Context size settings
    - Temperature settings
    - _Requirements: 4.3, 4.4_

- [ ] 5. Embeddings Support
  - Local embeddings for context
  - _Requirements: 5.1-5.3_

  - [ ] 5.1 Implement embeddings endpoint
    - Generate embeddings locally
    - Cache embeddings
    - _Requirements: 5.1_

  - [ ] 5.2 Implement embedding models
    - Support embedding models
    - Model selection
    - _Requirements: 5.2, 5.3_

- [ ] 6. Provider Integration
  - Integrate with provider abstraction
  - _Requirements: 1.4_

  - [ ] 6.1 Implement Provider trait
    - Implement Provider for Ollama
    - Register with ProviderManager
    - _Requirements: 1.4_

- [ ] 7. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ]* 8. Testing
  - Unit and integration tests

  - [ ]* 8.1 Unit tests for Ollama client
  - [ ]* 8.2 Unit tests for model management
  - [ ]* 8.3 Integration tests with mock Ollama
  - [ ]* 8.4 Integration tests with real Ollama (optional)
