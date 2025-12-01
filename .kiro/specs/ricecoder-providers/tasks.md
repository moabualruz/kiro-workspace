# Ricecoder AI Providers - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Implementation Plan

- [x] 1. Set up project structure and core interfaces

  - Create ricecoder-providers crate with proper module organization
  - Define core traits and error types
  - Set up dependencies (reqwest, tokio, serde, async-trait, thiserror, tracing)
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5_

  - [x] 1.1 Create crate structure and module organization

    - Create `src/lib.rs` with module declarations
    - Create `src/provider/mod.rs` for provider trait and registry
    - Create `src/models/mod.rs` for data structures
    - Create `src/config/mod.rs` for configuration
    - Create `src/error.rs` for error types
    - Create `src/providers/` directory for provider implementations
    - _Requirements: 1.1, 1.2_

  - [x] 1.2 Define Provider trait and core types

    - Implement `Provider` async trait with `id()`, `name()`, `models()`, `chat()`, `chat_stream()`, `count_tokens()`, `health_check()`
    - Define `ModelInfo`, `Capability`, `ChatRequest`, `ChatResponse`, `TokenUsage` structs
    - Define `ProviderError` enum with all error variants
    - _Requirements: 1.1, 1.2, 1.3, 1.4_

  - [x] 1.3 Implement ProviderRegistry

    - Create registry for dynamic provider registration
    - Implement provider discovery by ID and name
    - Support provider lifecycle management
    - _Requirements: 1.1_

  - [x] 1.4 Create ProviderManager

    - Implement central coordinator for provider operations
    - Add fallback and retry logic
    - Integrate with ProviderRegistry
    - _Requirements: 1.1_

  - [x] 1.5 Write property test for provider interface consistency

    - **Feature: ricecoder-providers, Property 1: Provider Interface Consistency**
    - **Validates: Requirements 1.1, 1.2**
    - Test that any provider implementation produces consistent behavior for same inputs

- [x] 2. Implement configuration system

  - Load and validate provider configuration from multiple sources
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

  - [x] 2.1 Create configuration data structures

    - Define `ProviderConfig`, `DefaultsConfig`, `ProviderSettings` structs
    - Define `ApiKeyConfig` for key management
    - Support per-command and per-action defaults
    - _Requirements: 3.1, 3.2, 3.3_

  - [x] 2.2 Implement configuration loading with precedence

    - Load from environment variables (highest priority)
    - Load from project config `./.agent/config.yaml`
    - Load from global config `~/Documents/.ricecoder/config.yaml`
    - Apply built-in defaults (lowest priority)
    - _Requirements: 3.4, 3.5_

  - [x] 2.3 Implement configuration validation

    - Validate provider settings are valid
    - Check API keys are present (from config or environment)
    - Validate models are available for selected provider
    - Validate context windows are reasonable
    - Fail fast on validation errors
    - _Requirements: 3.6_

  - [x] 2.4 Write property test for configuration precedence

    - **Feature: ricecoder-providers, Property 3: Configuration Precedence**
    - **Validates: Requirements 3.4, 3.5**
    - Test that environment variables override project config, which overrides global config

- [x] 3. Implement API key management

  - Secure credential handling and storage
  - _Requirements: 4.1, 4.2, 4.3, 4.4_

  - [x] 3.1 Implement ApiKeyManager

    - Support storing keys in config files
    - Support environment variable overrides (OPENAI_API_KEY, ANTHROPIC_API_KEY, etc.)
    - Implement key rotation support
    - _Requirements: 4.1, 4.2_

  - [x] 3.2 Implement key safety and redaction

    - Create redaction filter for logs and error messages
    - Ensure keys never appear in debug output
    - Implement secure error messages that don't expose credentials
    - _Requirements: 4.3_

  - [x] 3.3 Write property test for API key security

    - **Feature: ricecoder-providers, Property 5: API Key Security**
    - **Validates: Requirements 4.3**
    - Test that API keys never appear in logs, error messages, or debug output

- [x] 4. Implement core provider: OpenAI

  - Support GPT-4, GPT-4o, GPT-3.5-turbo models
  - _Requirements: 2.1_

  - [x] 4.1 Create OpenAI provider implementation

    - Implement `Provider` trait for OpenAI
    - Support GPT-4, GPT-4o, GPT-3.5-turbo models
    - Implement chat completion via OpenAI API
    - Implement streaming support
    - _Requirements: 2.1_

  - [x] 4.2 Implement token counting for OpenAI

    - Use tiktoken-rs for accurate token counting
    - Support all OpenAI models
    - Cache token counts for performance
    - _Requirements: 1.4_

  - [x] 4.3 Implement health check for OpenAI

    - Verify API key is valid
    - Check API availability
    - _Requirements: 1.1_

  - [x] 4.4 Write unit tests for OpenAI provider

    - Test chat completion with mock API
    - Test token counting accuracy
    - Test error handling (auth, rate limit, network)
    - Test streaming support

- [x] 5. Implement core provider: Anthropic

  - Support Claude 3, 3.5, 4 family models
  - _Requirements: 2.2_

  - [x] 5.1 Create Anthropic provider implementation

    - Implement `Provider` trait for Anthropic
    - Support Claude 3, 3.5, 4 family models
    - Implement chat completion via Anthropic API
    - Implement streaming support
    - _Requirements: 2.2_

  - [x] 5.2 Implement token counting for Anthropic

    - Use Anthropic's token counting API
    - Support all Claude models
    - Cache token counts for performance
    - _Requirements: 1.4_

  - [x] 5.3 Implement health check for Anthropic

    - Verify API key is valid
    - Check API availability
    - _Requirements: 1.1_

  - [x] 5.4 Write unit tests for Anthropic provider

    - Test chat completion with mock API
    - Test token counting accuracy
    - Test error handling (auth, rate limit, network)
    - Test streaming support

- [x] 6. Implement core provider: Ollama (local models)

  - Support local model execution via ollama
  - _Requirements: 2.4_

  - [x] 6.1 Create Ollama provider implementation

    - Implement `Provider` trait for Ollama
    - Support model listing from local ollama instance
    - Implement chat completion via Ollama API
    - Implement streaming support
    - _Requirements: 2.4_

  - [x] 6.2 Implement token counting for Ollama

    - Estimate token counts (no exact API available)
    - Use reasonable approximation (1 token ≈ 4 characters)
    - _Requirements: 1.4_

  - [x] 6.3 Implement health check for Ollama

    - Verify ollama service is running
    - Check connectivity to local instance
    - _Requirements: 1.1_

  - [x] 6.4 Write unit tests for Ollama provider

    - Test chat completion with mock ollama
    - Test model listing
    - Test error handling (connection, model not found)
    - Test streaming support

- [x] 7. Implement core provider: Google Gemini

  - Support Gemini models
  - _Requirements: 2.5_

  - [x] 7.1 Create Google provider implementation

    - Implement `Provider` trait for Google
    - Support Gemini models
    - Implement chat completion via Google API
    - Implement streaming support
    - _Requirements: 2.5_

  - [x] 7.2 Implement token counting for Google

    - Use Google's token counting API
    - Support all Gemini models
    - Cache token counts for performance
    - _Requirements: 1.4_

  - [x] 7.3 Implement health check for Google

    - Verify API key is valid
    - Check API availability
    - _Requirements: 1.1_

  - [x] 7.4 Write unit tests for Google provider

    - Test chat completion with mock API
    - Test token counting accuracy
    - Test error handling (auth, rate limit, network)
    - Test streaming support

- [x] 8. Implement context compaction system

  - Token-efficient context management for remote models
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

  - [x] 8.1 Create ContextCompactor interface and basic implementation

    - Define `ContextCompactor` trait
    - Implement token budget management
    - Implement basic content prioritization
    - _Requirements: 7.1_

  - [x] 8.2 Implement embedding-based content selection

    - Create embeddings cache
    - Implement relevance scoring using embeddings
    - Select most relevant content within token budget
    - _Requirements: 7.2_

  - [x] 8.3 Implement summary-based compaction

    - Create summary cache
    - Generate summaries for large files
    - Use summaries to reduce token count
    - _Requirements: 7.2, 7.3_

  - [x] 8.4 Implement privacy redaction

    - Create redaction rules for sensitive content
    - Redact PII, credentials, secrets before sending to remote models
    - Support custom redaction patterns
    - _Requirements: 7.4_

  - [x] 8.5 Write property test for context compaction

    - **Feature: ricecoder-providers, Property 4: Context Compaction Preservation**
    - **Validates: Requirements 7.1, 7.2**
    - Test that compaction preserves semantic meaning while reducing token count

- [x] 9. Implement token counting accuracy validation

  - Ensure token counting is accurate across providers
  - _Requirements: 1.4_

  - [x] 9.1 Create TokenCounter interface

    - Define unified token counting interface
    - Support provider-specific implementations
    - Cache token counts for performance
    - _Requirements: 1.4_

  - [x] 9.2 Write property test for token counting accuracy

    - **Feature: ricecoder-providers, Property 2: Token Counting Accuracy**
    - **Validates: Requirements 1.4**
    - Test that token counts are within 5% of actual tokens used by provider

- [x] 10. Implement provider health checks

  - Verify provider availability before use
  - _Requirements: 1.1_

  - [x] 10.1 Implement health check system

    - Add `health_check()` method to all providers
    - Implement caching of health check results
    - Implement timeout for health checks
    - _Requirements: 1.1_

  - [x] 10.2 Write property test for provider availability

    - **Feature: ricecoder-providers, Property 6: Provider Availability**
    - **Validates: Requirements 1.1**
    - Test that system verifies provider availability via health check before use

- [x] 11. Checkpoint - Ensure all tests pass

  - Run all unit and property-based tests
  - Verify no compiler warnings
  - Verify all requirements are covered
  - Ask the user if questions arise

- [x] 12. Integration testing

  - Test providers working together
  - _Requirements: 1.1, 2.1-2.5, 3.1-3.6, 4.1-4.4, 7.1-7.5_

  - [x] 12.1 Write integration tests for multi-provider fallback

    - Test fallback from primary to secondary provider
    - Test fallback chain with multiple providers
    - Test error handling in fallback scenarios

  - [x] 12.2 Write integration tests for configuration loading

    - Test loading from all configuration sources
    - Test precedence with multiple sources
    - Test validation of loaded configuration

  - [x] 12.3 Write integration tests for context compaction

    - Test compaction with real embeddings
    - Test compaction with real summaries
    - Test privacy redaction with real content

  - [x] 12.4 Write integration tests with mock providers

    - Test provider registry with multiple providers
    - Test provider manager orchestration
    - Test error handling across providers

- [x] 13. Final checkpoint - Ensure all tests pass

  - Run full test suite including integration tests
  - Verify no compiler warnings or clippy issues
  - Verify all requirements are satisfied
  - Ask the user if questions arise
