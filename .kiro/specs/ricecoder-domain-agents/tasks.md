# Ricecoder Domain-Specific Agents - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 3)

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Implementation Plan

- [ ] 1. Core Domain Agent Infrastructure
  - Set up crate structure
  - Define domain agent data models
  - _Requirements: 1.1, 1.2_

  - [ ] 1.1 Create domain agent data models
  - [ ] 1.2 Create DomainAgentManager

- [ ] 2. Domain Registry
  - Register domain agents
  - _Requirements: 2.1-2.3_

  - [ ] 2.1 Implement DomainRegistry
  - [ ] 2.2 Implement agent discovery
  - [ ]* 2.3 Write property test for domain detection
    - **Property 1: Domain Detection Accuracy**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 3. Knowledge Base
  - Domain knowledge storage
  - _Requirements: 3.1-3.3_

  - [ ] 3.1 Implement KnowledgeBase
  - [ ] 3.2 Implement knowledge loading
  - [ ]* 3.3 Write property test for knowledge relevance
    - **Property 2: Knowledge Application Relevance**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 4. Web Agent
  - Frontend/web development agent
  - _Requirements: 4.1-4.2_

  - [ ] 4.1 Implement WebAgent
  - [ ] 4.2 Implement web best practices

- [ ] 5. Backend Agent
  - Backend/API development agent
  - _Requirements: 5.1-5.2_

  - [ ] 5.1 Implement BackendAgent
  - [ ] 5.2 Implement backend best practices

- [ ] 6. DevOps Agent
  - Infrastructure/deployment agent
  - _Requirements: 6.1-6.2_

  - [ ] 6.1 Implement DevOpsAgent
  - [ ] 6.2 Implement DevOps best practices

- [ ] 7. Database Agent
  - Database design/optimization agent
  - _Requirements: 7.1-7.2_

  - [ ] 7.1 Implement DatabaseAgent
  - [ ] 7.2 Implement database best practices

- [ ] 8. Mobile Agent
  - Mobile app development agent
  - _Requirements: 8.1-8.2_

  - [ ] 8.1 Implement MobileAgent
  - [ ] 8.2 Implement mobile best practices

- [ ] 9. Checkpoint - Ensure all tests pass

- [ ]* 10. Testing
  - [ ]* 10.1 Unit tests for domain registry
  - [ ]* 10.2 Unit tests for knowledge base
  - [ ]* 10.3 Integration tests for domain agents
