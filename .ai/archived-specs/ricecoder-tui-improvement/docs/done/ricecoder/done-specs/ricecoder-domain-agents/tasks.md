# Ricecoder Domain-Specific Agents - Tasks

**Status**: TASKS PHASE - IMPLEMENTATION IN PROGRESS

**Date**: December 6, 2025

**Phase**: Post-MVP (Phase 3)

**Implementation Location**: `projects/ricecoder/crates/ricecoder-agents/` (extends existing agent framework)

**Current Status**: Core infrastructure complete; domain agents implemented; remaining work: backend configuration, custom domain support, and final testing

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-agents/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-agents/src/` (co-located with code)
- ✅ Configuration: `projects/ricecoder/config/domains/`
- ✅ Configuration Schema: `projects/ricecoder/config/schemas/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Implementation Plan

- [x] 1. Domain Agent Data Models and Types

  - Extend existing agent framework with domain-specific types
  - _Requirements: 1.1, 2.1, 3.1_

  - [x] 1.1 Create domain agent data models

    - Define `DomainAgent`, `DomainCapability`, `DomainKnowledge` structs in `src/domain/models.rs`
    - Define `TechRecommendation`, `BestPractice`, `Pattern`, `AntiPattern` types
    - Define `SharedContext` and `Recommendation` types for cross-domain coordination
    - Define `Conflict`, `ConflictType`, `ConflictReport` types for conflict detection
    - Define error types using `thiserror` in `src/domain/error.rs`
    - _Requirements: 1.1, 2.1, 3.1_

  - [x] 1.2 Create domain module structure

    - Create `src/domain/mod.rs` with module organization
    - Create `src/domain/models.rs` for data models
    - Create `src/domain/error.rs` for error types
    - Create `src/domain/registry.rs` for domain registry
    - Create `src/domain/factory.rs` for agent factory
    - Create `src/domain/knowledge.rs` for knowledge base
    - Create `src/domain/context.rs` for shared context manager
    - Create `src/domain/conflict.rs` for conflict detection
    - Create `src/domain/coordinator.rs` for multi-agent coordination
    - _Requirements: 1.1, 2.1, 3.1_

- [x] 2. Configuration Schema and Validation

  - Define and validate domain configuration structure
  - _Requirements: 5.5_

  - [x] 2.1 Create JSON Schema for domain configuration

    - Create `config/schemas/domain.schema.json` with complete schema
    - Define schema for capabilities, best practices, technology recommendations
    - Include validation rules for required fields and types
    - Support extensibility for custom domains
    - _Requirements: 5.5_

  - [x] 2.2 Implement configuration loader and validator
    - Create configuration loading from YAML/JSON files in `config/domains/`
    - Implement schema validation using `jsonschema` crate
    - Provide clear error messages for invalid configurations
    - Support configuration hot-reload without restart
    - _Requirements: 5.5_

- [x] 3. Domain Registry and Factory

  - Implement agent discovery and creation for domain-specific agents
  - _Requirements: 1.1, 2.1, 3.1, 5.1-5.2_

  - [x] 3.1 Implement DomainRegistry with auto-discovery

    - Create `DomainRegistry` struct that extends existing `AgentRegistry`
    - Auto-discover domains from configuration files in `config/domains/`
    - Register domain agents by domain type (web, backend, devops, custom)
    - Provide agent lookup and discovery by domain
    - Support agent capability queries
    - Support adding new domains through configuration without code changes
    - _Requirements: 1.1, 2.1, 3.1, 5.1-5.2_

  - [x] 3.2 Implement AgentFactory with extensibility

    - Create `AgentFactory` that creates domain agent instances
    - Load domain-specific configuration from YAML/JSON files
    - Load domain-specific knowledge from configuration
    - Initialize agent capabilities based on configuration
    - Support factory pattern for extensibility
    - Support creating agents for any domain defined in configuration
    - Enable adding new domains without modifying factory code
    - _Requirements: 1.1, 2.1, 3.1, 5.2_

  - [x] 3.3 Write property test for web agent routing

    - **Feature: ricecoder-domain-agents, Property 1: Web Agent Domain Routing**
    - **Validates: Requirements 1.1-1.6**
    - Test that web domain requests route to web agent
    - Test that web agent provides recommendations for web technologies

  - [x] 3.4 Write property test for backend agent routing

    - **Feature: ricecoder-domain-agents, Property 2: Backend Agent Domain Routing**
    - **Validates: Requirements 2.1-2.6**
    - Test that backend domain requests route to backend agent
    - Test that backend agent provides recommendations for backend technologies

  - [x] 3.5 Write property test for DevOps agent routing

    - **Feature: ricecoder-domain-agents, Property 3: DevOps Agent Domain Routing**
    - **Validates: Requirements 3.1-3.6**
    - Test that DevOps domain requests route to DevOps agent
    - Test that DevOps agent provides recommendations for DevOps technologies

- [x] 4. Knowledge Base System

  - Implement domain knowledge storage and retrieval
  - _Requirements: 1.2-1.6, 2.2-2.6, 3.2-3.6_

  - [x] 4.1 Implement KnowledgeBase

    - Create `KnowledgeBase` struct for storing domain expertise
    - Store best practices, patterns, anti-patterns per domain
    - Store technology recommendations (frameworks, tools, libraries)
    - Provide knowledge lookup by domain and technology
    - Support knowledge versioning and updates
    - _Requirements: 1.2-1.6, 2.2-2.6, 3.2-3.6_

  - [x] 4.2 Implement configuration-driven knowledge loading
    - Load domain knowledge from YAML/JSON configuration files in `config/domains/`
    - Validate knowledge structure against schema on load
    - Support hot-reload of knowledge without restart
    - Implement configuration file watcher for automatic reload
    - Implement configuration-driven architecture pattern per steering guidelines
    - _Requirements: 1.2-1.6, 2.2-2.6, 3.2-3.6_

  - [x] 4.3 Write property test for knowledge relevance
    - **Feature: ricecoder-domain-agents, Property 4: Knowledge Application Relevance**
    - **Validates: Requirements 1.2-1.6, 2.2-2.6, 3.2-3.6**
    - Test that recommendations are relevant to domain
    - Test that recommendations include appropriate technologies

- [x] 5. Web Development Agent

  - Implement specialized web development agent
  - _Requirements: 1.1-1.6_

  - [x] 5.1 Implement WebAgent struct and Agent trait

    - Create `src/domain/agents/web.rs`
    - Implement `Agent` trait for web domain
    - Support frontend framework recommendations (React, Vue, Angular)
    - Support styling guidance (CSS, Tailwind, styled-components)
    - Support build tool recommendations (Vite, Webpack)
    - Support testing framework recommendations (Jest, Vitest, Playwright)
    - Support performance optimization guidance
    - Support deployment pattern recommendations
    - _Requirements: 1.1-1.6_

  - [x] 5.2 Implement web domain configuration

    - Create `config/domains/web.yaml` with web-specific best practices
    - Configure web technology recommendations (React, Vue, Angular, Vite, Webpack, Jest, Vitest, Playwright)
    - Define web-specific patterns and anti-patterns
    - Include styling guidance (CSS, Tailwind, styled-components)
    - Include performance optimization recommendations
    - Include deployment pattern recommendations
    - Validate configuration against schema
    - _Requirements: 1.1-1.6_

- [x] 6. Backend Development Agent

  - Implement specialized backend development agent
  - _Requirements: 2.1-2.6_

  - [x] 6.1 Implement BackendAgent struct and Agent trait

    - Create `src/domain/agents/backend.rs`
    - Implement `Agent` trait for backend domain
    - Support API design pattern recommendations (REST, GraphQL, gRPC)
    - Support architecture guidance (microservices, monolithic, serverless)
    - Support database design recommendations (relational, NoSQL, graph)
    - Support scalability guidance (caching, load balancing, horizontal scaling)
    - Support security pattern recommendations (auth, authorization, data protection)
    - Support observability setup guidance (logging, metrics, tracing)
    - _Requirements: 2.1-2.6_

  - [x] 6.2 Implement backend domain configuration
    - Create `config/domains/backend.yaml` with backend-specific best practices
    - Configure backend technology recommendations (REST, GraphQL, gRPC, microservices, monolithic, serverless)
    - Configure database recommendations (relational, NoSQL, graph)
    - Include scalability guidance (caching, load balancing, horizontal scaling)
    - Include security pattern recommendations (auth, authorization, data protection)
    - Include observability setup guidance (logging, metrics, tracing)
    - Define backend-specific patterns and anti-patterns
    - Validate configuration against schema
    - _Requirements: 2.1-2.6_

- [x] 7. DevOps Agent

  - Implement specialized DevOps agent
  - _Requirements: 3.1-3.6_

  - [x] 7.1 Implement DevOpsAgent struct and Agent trait

    - Create `src/domain/agents/devops.rs`
    - Implement `Agent` trait for DevOps domain
    - Support CI/CD pipeline recommendations (GitHub Actions, GitLab CI, Jenkins)
    - Support Infrastructure as Code guidance (Terraform, CloudFormation, Ansible)
    - Support containerization recommendations (Docker, Kubernetes)
    - Support observability infrastructure guidance (monitoring, logging, alerting)
    - Support security scanning setup recommendations
    - Support auto-scaling configuration guidance
    - _Requirements: 3.1-3.6_

  - [x] 7.2 Implement DevOps domain configuration

    - Create `config/domains/devops.yaml` with DevOps-specific best practices
    - Configure CI/CD recommendations (GitHub Actions, GitLab CI, Jenkins)
    - Configure Infrastructure as Code recommendations (Terraform, CloudFormation, Ansible)
    - Configure containerization recommendations (Docker, Kubernetes)
    - Include observability infrastructure guidance (monitoring, logging, alerting)
    - Include security scanning setup recommendations
    - Include auto-scaling configuration guidance
    - Define DevOps-specific patterns and anti-patterns
    - Validate configuration against schema
    - _Requirements: 3.1-3.6_

- [x] 8. Shared Context Manager

  - Implement cross-domain context sharing
  - _Requirements: 4.1-4.3_

  - [x] 8.1 Implement SharedContextManager

    - Create `src/domain/context.rs`
    - Maintain cross-domain context (project type, tech stack, constraints)
    - Provide context sharing between agents
    - Track dependencies between recommendations
    - Enable agents to query other agents' recommendations
    - _Requirements: 4.1-4.3_

  - [x] 8.2 Implement context update and query operations

    - Update shared context from agent recommendations
    - Query context for cross-domain coordination
    - Support context serialization and persistence
    - _Requirements: 4.1-4.3_

  - [x] 8.3 Write property test for context sharing

    - **Feature: ricecoder-domain-agents, Property 5: Cross-Domain Context Sharing**
    - **Validates: Requirements 4.1-4.2**
    - Test that context is shared between agents
    - Test that all agents have access to shared project context

- [x] 9. Conflict Detection and Resolution

  - Implement conflict detection between agent recommendations
  - _Requirements: 4.4-4.5_

  - [x] 9.1 Implement ConflictDetector

    - Create `src/domain/conflict.rs`
    - Detect conflicting recommendations from different agents
    - Analyze conflict sources and rationale
    - Generate conflict reports with analysis
    - _Requirements: 4.4-4.5_

  - [x] 9.2 Implement conflict presentation logic

    - Format conflicts for user presentation
    - Include rationale for each conflicting recommendation
    - Suggest resolution strategies
    - _Requirements: 4.4-4.5_

  - [x] 9.3 Write property test for conflict detection

    - **Feature: ricecoder-domain-agents, Property 8: Conflict Detection and Reporting**
    - **Validates: Requirements 4.5**
    - Test that conflicting recommendations are detected
    - Test that conflicts include clear rationale

- [x] 10. Agent Coordination

  - Implement multi-agent coordination workflows
  - _Requirements: 4.1-4.5_

  - [x] 10.1 Implement cross-domain request routing

    - Create `src/domain/coordinator.rs` extending existing orchestrator
    - Route requests to multiple agents when needed
    - Coordinate responses across agents
    - Sequence operations in correct order
    - _Requirements: 4.1-4.3_

  - [x] 10.2 Implement full-stack planning coordination

    - Coordinate recommendations across frontend, backend, infrastructure
    - Ensure consistency across domains
    - Detect and report conflicts
    - _Requirements: 4.1-4.5_

  - [x] 10.3 Write property test for full-stack coordination

    - **Feature: ricecoder-domain-agents, Property 6: Full-Stack Coordination**
    - **Validates: Requirements 4.3**
    - Test that recommendations are coordinated across domains
    - Test that recommendations are consistent

  - [x] 10.4 Write property test for operation sequencing

    - **Feature: ricecoder-domain-agents, Property 7: Operation Sequencing**
    - **Validates: Requirements 4.4**
    - Test that operations are sequenced correctly
    - Test that dependencies are respected

- [x] 11. Custom Domain Support

  - Enable users to add new domain agents through configuration
  - _Requirements: 5.1-5.5_

  - [x] 11.1 Create domain configuration template

    - Create `config/domains/template.yaml` as a template for new domains
    - Document all available configuration options
    - Include examples for different domain types
    - Document schema requirements and validation rules
    - _Requirements: 5.1-5.5_

  - [x] 11.2 Create documentation for adding custom domains

    - Document how to add new domains through configuration
    - Provide step-by-step guide for creating domain configuration files
    - Include examples (e.g., Mobile Development, Data Science domains)
    - Document configuration schema and validation
    - Update wiki with custom domain guide
    - _Requirements: 5.1-5.5_

  - [x] 11.3 Write property test for auto-discovery

    - **Feature: ricecoder-domain-agents, Property 9: Auto-Discovery of New Domains**
    - **Validates: Requirements 5.1-5.2**
    - Test that new domain configs are auto-discovered
    - Test that discovered domains are immediately available

  - [x] 11.4 Write property test for agent creation

    - **Feature: ricecoder-domain-agents, Property 10: Configuration-Driven Agent Creation**
    - **Validates: Requirements 5.2**
    - Test that agents are created from configuration
    - Test that agents work without code changes

  - [x] 11.5 Write property test for hot-reload
    - **Feature: ricecoder-domain-agents, Property 11: Hot-Reload Configuration**
    - **Validates: Requirements 5.3**
    - Test that configuration changes are detected
    - Test that agents are updated without restart

  - [x] 11.6 Write property test for custom domains
    - **Feature: ricecoder-domain-agents, Property 12: Custom Domain Support**
    - **Validates: Requirements 5.4**
    - Test that custom domains work identically to built-in domains
    - Test that recommendations are provided for custom domains

  - [x] 11.7 Write property test for configuration validation

    - **Feature: ricecoder-domain-agents, Property 13: Configuration Validation and Error Handling**
    - **Validates: Requirements 5.5**
    - Test that invalid configurations are rejected
    - Test that error messages are clear
    - Test that existing configuration is maintained on error

- [x] 12. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 13. Integration Testing

  - [x] 13.1 Write unit tests for DomainRegistry

    - Test agent registration and lookup by domain
    - Test agent discovery and capability queries
    - Test auto-discovery of configuration files
    - Test adding new domains through configuration
    - _Requirements: 1.1, 2.1, 3.1_

  - [x] 13.2 Write unit tests for KnowledgeBase

    - Test knowledge storage and retrieval
    - Test technology recommendations lookup
    - Test knowledge validation
    - Test hot-reload of configuration
    - _Requirements: 1.2-1.6, 2.2-2.6, 3.2-3.6_

  - [x] 13.3 Write integration tests for multi-agent coordination

    - Test cross-domain workflows
    - Test context sharing between agents
    - Test conflict detection and reporting
    - _Requirements: 4.1-4.5_

  - [x] 13.4 Write integration tests for full-stack planning

    - Test coordinated recommendations across domains
    - Test operation sequencing
    - Test consistency validation
    - _Requirements: 4.1-4.5_

  - [x] 13.5 Write integration tests for custom domain support

    - Test adding new domains through configuration
    - Test auto-discovery of new domains
    - Test creating agents for custom domains
    - _Requirements: 1.1, 2.1, 3.1_

- [x] 14. Final Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.
