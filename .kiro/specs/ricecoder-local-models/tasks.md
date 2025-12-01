# Ricecoder Local Models - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Implementation Plan

- [ ] 1. Core Ollama Integration
  - Set up crate structure for ricecoder-local-models
  - Implement Ollama client
  - _Requirements: 1.1, 1.2, 1.3_

  - [ ] 1.1 Create OllamaClient
    - HTTP client for Ollama API
    - Base URL configuration
    - Connection management
    - _Requirements: 1.1_

  - [ ] 1.2 Implement chat endpoint
    - Send chat requests
    - Handle responses
    - Support system prompts
    - _Requirements: 1.2_

  - [ ] 1.3 Implement streaming
    - Stream chat responses
    - Handle partial responses
    - Progress callbacks
    - _Requirements: 1.3_

  - [ ]* 1.4 Write property test for offline availability
    - **Property 1: Offline Availability**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 2. Model Management
  - List, pull, and manage models
  - _Requirements: 2.1-2.5_

  - [ ] 2.1 Implement model listing
    - List available models
    - Get model details
    - Cache model metadata
    - _Requirements: 2.1, 2.2_

  - [ ] 2.2 Implement model pulling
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
